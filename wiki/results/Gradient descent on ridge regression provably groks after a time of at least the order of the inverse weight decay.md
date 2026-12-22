---
type: result
summary: With many more features than examples and a small ridge penalty, gradient descent on a linear model fits the training set early, keeps a large test error for a time of at least the order of the inverse penalty, and ends with a small one.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2026grok]]"
locator: "Theorem 4.2; Theorems 4.4 to 4.6"
assumes: ["[[Independent samples from a distribution]]", "[[Noiseless linear target]]", "[[Linear predictor]]", "[[Squared loss]]", "[[Ridge penalty on the weights]]", "[[Gradient descent (definition)]]", "[[Gaussian initialization of the weights of a single-layer network]]", "[[More parameters than samples]]"]
models: ["[[Linear regression]]", "[[Teacher-student setup]]"]
shows: ["[[Grokking]]"]
supports: ["[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]"]
about: ["[[Grokking]]"]
review: draft
---

Train a model that is linear in $m$ fixed features, $f(x;\theta)=\theta^\top\psi(x)$ with $\lVert\psi(x)\rVert\le \Lambda$, on $n$ independent examples whose labels are $\theta^{\star\top}\psi(x)$, without noise. Start from $\theta_0\sim\mathcal{N}(0,\nu^2I_m)$ and use [[Gradient descent (definition)|gradient descent]] with the learning rate $\eta$ on $\hat R(\theta)+\frac\lambda2\lVert\theta\rVert^2$, where $\hat R$ is half the mean squared error on the training set. Let $R$ be the expected squared error on a new input.

Fix $\varepsilon>0$, a level $c\ge\varepsilon$ and a probability of failure $\delta\in(0,1)$. Suppose that $n$ is large enough, that $m-n$ is large enough, that $\lambda$ is small enough, and that $\eta<1/(\lambda+\Lambda^2)$. Then with probability at least $1-\delta$ three things hold.

- **The fit is early.** The last step $t_1$ at which $\hat R(\theta_t)\ge\varepsilon$ satisfies
$$t_1\le\frac{n\,\log\bigl(6\Lambda^2\lVert\theta_0\rVert^2/\varepsilon\bigr)}{2\,\eta\,\kappa},$$
where $\kappa$ is the smallest positive eigenvalue of $\Psi^\top\Psi$ for the matrix $\Psi$ of the training features. The bound does not contain $\lambda$.
- **Generalization is late.** The first step $t_2$ at which $R(\theta_t)\le c$ satisfies
$$t_2\ge\frac{1}{4\eta\lambda}\,\log\left(\frac{(m-n)\,\nu^2}{2\bigl(\sqrt{c/\gamma}+\lVert\theta^\star\rVert\bigr)^2}\right),$$
where $\gamma$ is the smallest eigenvalue of $\mathbb{E}[\psi(x)\psi(x)^\top]$.
- **It comes.** $R(\theta_t)\le\varepsilon$ for every large enough $t$.

So the delay $t_2-t_1$ grows without bound as $\lambda\to0$.

> [!notation]
> - $\psi$ — the map from an input to its $m$ features, which is not trained. The source writes it `φ`.
> - $\Psi$ — the $n\times m$ matrix of the features of the training inputs.
> - $\Lambda$ — a bound on the norm of the features.
> - $\delta$ — the probability that the three claims fail.
> - $\nu$ — the standard deviation of each entry of the start.
> - $\varepsilon$ — the level of the loss that counts as a fit, and as generalization at the end.
> - $c$ — the level of the test error above which the model does not generalize.
> - $\kappa$ — the smallest positive eigenvalue of $\Psi^\top\Psi$.
> - $\gamma$ — the smallest eigenvalue of the second-moment matrix of the features.
> - $t_1$, $t_2$ — the last step at which the training set is not fitted, and the first at which the test error is at most $c$.

```quote
Specifically, we prove that the following stages occur: (i) the model overfits the training data early during training; (ii) poor generalization persists long after overfitting has manifested; and (iii) the generalization error eventually becomes arbitrarily small. [...] For all $\epsilon>0$, let $c\geq\epsilon$ be arbitrary. [...] Moreover, $L(\bm{\theta}^{(t)})\leq\epsilon$ for all sufficiently large $t$.
```

## Proof

In Appendix A of the source. The training data act only on the part of $\theta$ that lies in the span of the training features. That part is fitted at a rate of $\eta\kappa/n$ per step, against which a small $\lambda$ does not count. The part orthogonal to the span has no effect on the training loss. It shrinks by the factor $1-\eta\lambda$ in each step and by nothing else, and as long as it is large the test error is large. When $m-n$ is large, a random start has a large orthogonal part. In the end gradient descent converges to the minimum of the regularized loss, whose norm is bounded, and a uniform bound over predictors of that norm gives the small test error.

## Remarks

- "Large enough" and "small enough" are conditions up to numerical constants that the source does not give: $n=\Omega\bigl(\Lambda^4\lVert\theta^\star\rVert^4\varepsilon^{-2}\log(1/\delta)\bigr)$, $m-n=\Omega\bigl(\max\{\log(1/\delta),\lVert\theta^\star\rVert^2/\nu^2,c/(\gamma\nu^2)\}\bigr)$ and $\lambda=O\bigl(\min\{\varepsilon/\lVert\theta^\star\rVert^2,\Lambda\sqrt\varepsilon/\lVert\theta^\star\rVert\}\bigr)$. The second asks for a start whose norm is large compared with that of the target.
- It supports [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] in all of its steps, the fall of the test error included, which [[Gradient flow with small weight decay has two timescales]] leaves open. It does so for linear models only.
- The upper bound on $t_1$ and the lower bound on $t_2$ depend on the scale of the start through logarithms.
- The test error is a squared error and not an accuracy. The delay is therefore not made by a threshold on an accuracy, although it is the time between two levels.
- The model has no features that could be learned and no circuits, so grokking needs neither.
