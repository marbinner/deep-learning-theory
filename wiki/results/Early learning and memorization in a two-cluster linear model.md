---
type: result
summary: In a two-cluster Gaussian mixture with labels replaced uniformly over the two classes, gradient descent on the cross-entropy learns the true separator and then memorizes every noisy label when d/n is just below one.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2020early]]"
locator: "Theorem 1 (informal), Section 3 and Appendix A"
models: ["[[Gaussian mixture classification]]"]
assumes: ["[[Gaussian mixture classification task]]", "[[Labels resampled uniformly over the classes]]", "[[Linear predictor]]", "[[Cross-entropy loss]]", "[[Gradient descent (definition)]]", "[[Random initialization on a sphere]]", "[[Proportional asymptotics]]"]
about: ["[[Learning with noisy labels]]"]
review: draft
---

Let the data be the two-cluster [[Gaussian mixture classification task]] with cluster variance $\nu$, so that the inputs lie around the two centres $\pm v^\star/\sqrt{d}$ and the clean label of an input is the cluster it belongs to. Let each training label be replaced, with probability $\Delta_{\text{rep}}$ and independently of the others, by a label drawn uniformly from the two classes, so that it is wrong with probability $\Delta_{\text{rep}}/2$ ([[Labels resampled uniformly over the classes|labels resampled uniformly over the classes]]). Let the model be a [[Linear predictor|linear predictor]] trained by [[Gradient descent (definition)|gradient descent]] with a fixed step size $\eta < 1$, in the parametrization of the source, on the [[cross-entropy loss]], from an initialization drawn at random on the sphere of radius $2$ ([[Random initialization on a sphere|random initialization on a sphere]]). Take $n, d \to \infty$ with $d/n \in (1 - \Delta_{\text{rep}}/2, 1)$, with $\nu$ below a constant that depends on $\Delta_{\text{rep}}$, and with $\Delta_{\text{rep}} \le 1/2$, the case that Appendix A.1 assumes ([[Proportional asymptotics|proportional asymptotics]]). Then, with probability tending to one, there is a time $T = \Omega(1/\eta)$ such that

- for $t < T$ the negative gradient is well correlated with the direction $v^\star/\sqrt{d}$ of the clusters, and at $t = T$ the classifier has higher accuracy on the wrongly labelled examples than at initialization;
- between $t = 0$ and $t = T$ the magnitudes of the gradient coefficients of the examples with clean labels decrease while those of the examples with wrong labels increase;
- as $t \to \infty$ the classifier memorizes every noisy label.

> [!notation]
> - $T$ — the first time at which the weight vector's correlation with the direction of the clusters reaches one tenth.

```quote
Denote by $\{\Theta_{t}\}$ the iterates of gradient descent with step size $\eta$.
For any $\Delta\in(0,1)$, there exists a constant $\sigma_{\Delta}$ such that, if $\sigma\leq\sigma_{\Delta}$
and $p/n\in(1-\Delta/2,1)$, then with probability $1-o(1)$ as $n,p\to\infty$ there exists a $T=\Omega(1/\eta)$ such that:

- •

Early learning succeeds: For $t<T$, $-\nabla\mathcal{L}(\Theta_{t})$ is well correlated with the correct separator $\mathbf{v}$, and at $t=T$ the classifier has higher accuracy on the wrongly labeled examples than at initialization.

- •

Gradients from correct examples vanish: Between $t=0$ and $t=T$, the magnitudes of the coefficients $\left(\mathcal{S}(\Theta_{t}\mathbf{x}^{[i]})_{c}-\mathbf{y}^{[i]}_{c}\right)$ corresponding to examples with clean labels decreases while the magnitudes of the coefficients for examples with wrong labels increases.

- •

Memorization occurs: As $t\to\infty$, the classifier $\Theta_{t}$ memorizes all noisy labels.
```

## Proof

The source proves the three claims in Appendix A: Proposition 3 gives the correlation of the gradient with the direction of the clusters, Proposition 5 gives the growth and decay of the coefficients, Theorem 4 gives the accuracy on the wrongly labelled examples, and Theorem 6 shows that the noisy classes are linearly separable, after which gradient descent on the logistic loss memorizes them (Appendix A.4). The proof holds under the assumptions of Appendix A.1, including the step size $\eta < 1$ and the initialization on the sphere of radius $2$.

## Remarks

- **The source's symbols.** The source writes the input dimension as `p`, the cluster noise as `\sigma`, the replacement probability as `\Delta`, the direction of the clusters as `\mathbf{v}`, and the two rows of the softmax classifier as `\Theta_{1}` and `\Theta_{2}`. This note writes the input dimension as $d$, the cluster variance as $\nu = \sigma^2$, the replacement probability as $\Delta_{\text{rep}}$, and the direction as $v^\star/\sqrt{d}$ of the [[Gaussian mixture classification task]]; the weight vector of the [[Linear predictor|linear predictor]] is the difference of the two rows, which is the only combination the two-class cross-entropy depends on (Appendix A.1).
- **The labels.** The source uses one-hot labels in $\{0,1\}^2$; the two-cluster task uses labels $\pm 1$. For two classes the two encodings differ by an affine map, and the statement is written in the labels of the task.
- **The replacement probability.** The source states Theorem 1 for any $\Delta_{\text{rep}} \in (0,1)$. Appendix A.1 assumes $\Delta_{\text{rep}} \le 1/2$ for convenience and says that the argument extends to any $\Delta_{\text{rep}}$ bounded away from one, so the statement above is the case that the appendix proves.
- **The step size.** The source writes the iteration on the two rows of the softmax classifier and states its condition as $\eta < 1$ for its step size. The statement above is written for the difference of the two rows, which is the [[Linear predictor|linear predictor]]; the condition is the source's and is not translated.
- **What the theorem is about.** It is about a linear classifier on a two-cluster Gaussian mixture. It does not show that a deep network trained on noisy labels behaves in the same way; the source says that bridging the linear and nonlinear models is left for future work (Section 7).
- **The regime.** The ratio $d/n$ lies just below one, so the number of parameters is slightly smaller than the number of samples, and the noisy data are linearly separable with probability tending to one (Theorem 6). The theorem is asymptotic in $n$ and $d$ and says nothing about a fixed finite sample.
