---
type: result
summary: For a homogeneous network trained by gradient flow with the exponential loss, a smoothed normalized margin never decreases once the training loss is below the separation threshold.
rigor: proved
kind: theorem
provenance: published
source: "[[lyu2020gradient]]"
locator: "Theorem 4.1"
assumes: ["[[Homogeneous network training conditions]]", "[[Locally Lipschitz network output with a chain rule]]", "[[No explicit regularization]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, initialization, regime]
uses: ["[[Smoothed normalized margin]]"]
quantity: ["[[Smoothed normalized margin]]"]
about: ["[[Implicit bias of homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ with a [[locally Lipschitz network output with a chain rule]], trained on data $(x_i, y_i)$ by [[Gradient flow (definition)|gradient flow]] under the [[homogeneous network training conditions]]. Then there is an $O(\lVert \theta \rVert^{-L})$-additive approximation of the [[smoothed normalized margin]],

$$\tilde\gamma(\theta) = \frac{\log \frac{1}{\mathcal{L}(\theta)}}{\lVert \theta \rVert^L} ,$$

such that for almost every $t > t_0$:

- $\tilde\gamma(\theta_t)$ is non-decreasing in $t$;
- either $\tilde\gamma(\theta_t)$ is strictly increasing or the direction $\theta_t / \lVert \theta_t \rVert$ does not change;
- the training loss $\mathcal{L}(\theta_t) \to 0$ and the parameter norm $\lVert \theta_t \rVert \to \infty$ as $t \to \infty$, and so $\lvert \bar\gamma(\theta_t) - \tilde\gamma(\theta_t) \rvert \to 0$.

```quote
Under assumptions (A1) - (A4), there exists an $O(\|{\bm{\theta}}\|_{2}^{-L})$-additive approximation function $\tilde{\gamma}({\bm{\theta}})$ for the normalized margin such that the following statements are true for gradient flow:

- 1.

For a.e. $t>t_{0}$, $\frac{d}{dt}\tilde{\gamma}({\bm{\theta}}(t))\geq 0$;

- 2.

For a.e. $t>t_{0}$, either $\frac{d}{dt}\tilde{\gamma}({\bm{\theta}}(t))>0$ or $\frac{d}{dt}\frac{{\bm{\theta}}(t)}{\|{\bm{\theta}}(t)\|_{2}}=0$;

- 3.

$\mathcal{L}({\bm{\theta}}(t))\to 0$ and $\|{\bm{\theta}}(t)\|_{2}\to\infty$ as $t\to+\infty$; therefore, $\lvert\bar{\gamma}({\bm{\theta}}(t))-\tilde{\gamma}({\bm{\theta}}(t))\rvert\to 0$.
```

## Proof

In the source, Theorem 4.1, which is a corollary of its Theorem A.7. The proof decomposes the dynamics into the radial and tangential parts of the gradient and shows that the growth of the parameter norm is paid for by the growth of the smoothed margin.

## Remarks

- The monotonicity holds once the training loss is below the separation threshold; nothing is claimed about the first phase of training.
- The same statement holds for [[Gradient descent (definition)|gradient descent]] with a different smoothed margin that approximates the normalized margin multiplicatively: [[Gradient descent increases a smoothed normalized margin on a homogeneous network]].
- Because $\tilde\gamma$ is bounded above by the normalized margin, which is bounded on the unit sphere, the monotone convergence theorem gives that both limits exist and are equal; this is what the convergence to a [[maximum-margin problem for homogeneous networks|KKT point]] rests on.
- The source extends the statement to losses with an exponential tail, including the logistic loss, by replacing $\log \frac{1}{\mathcal{L}}$ with the inverse loss of $\mathcal{L}$ (its Appendix A).
- The statement is about any training set with labels in $\{-1, 1\}$ and any starting point from which training reaches the separation threshold. The training loss is the sum of the losses alone, so there is [[no explicit regularization]].
