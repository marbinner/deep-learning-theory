---
type: result
summary: A sufficiently wide ReLU network trained to convergence by gradient flow on the squared loss predicts, on any test input, what kernel regression with the limiting neural tangent kernel predicts.
rigor: proved
kind: theorem
provenance: published
source: "[[arora2019exact]]"
locator: "Theorem 3.2"
assumes: ["[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Neural tangent kernel (definition)]]", "[[The tangent kernel of a wide network converges to a deterministic limit at initialization]]"]
frameworks: ["[[Neural tangent kernel]]"]
about: ["[[Predicting the learned function from early training]]"]
review: draft
---

Let $\varphi$ be the rectified linear activation, $\varphi(u) = \max(0, u)$, let the network have $L$ hidden layers of equal width $m$ with the parameterization of the source, and let $\Theta(X, X) \in \mathbb{R}^{n \times n}$ be the limiting neural tangent kernel evaluated on the $n$ training inputs, with smallest eigenvalue $\lambda_{\min}(\Theta(X, X))$. The width $m$ is finite and bounded below by a condition the theorem states; no limit of the width is taken. Let $f(x; \theta)$ be the output of the network on input $x$ at parameters $\theta$, trained to convergence by minimizing the squared loss

$$\mathcal{L}(\theta) = \frac{1}{2} \sum_{i=1}^{n} \bigl( f(x_i; \theta) - y_i \bigr)^2$$

over the $n$ training pairs, in the source's Lemma 3.1 by gradient descent with infinitesimally small learning rate, which is gradient flow. Let

$$f_{\mathrm{nn}}(x) = \lim_{t \to \infty} \kappa\, f(x; \theta_t)$$

be the prediction of the network at the end of training, where $\kappa > 0$ is a constant multiplier on the output, chosen so that the output at initialization is close to zero, as the source explains. Let

$$f_{\mathrm{ntk}}(x) = \Theta(x, X)^\top \Theta(X, X)^{-1} y$$

be the kernel regression predictor with the limiting kernel, which the source gives as the closed form of its Equation (5) at $t \to \infty$ under the assumption that the training outputs start at zero.

If $1/\kappa$ is a polynomial in $1/\varepsilon$ and $\log(n/\delta)$, and $m$ is at least a polynomial in $1/\kappa$, $L$, $1/\lambda_{\min}(\Theta(X, X))$, $n$ and $\log(1/\delta)$, then for every test input $x$ with $\lVert x \rVert = 1$, with probability at least $1 - \delta$ over the random initialization,

$$\bigl| f_{\mathrm{nn}}(x) - f_{\mathrm{ntk}}(x) \bigr| \le \varepsilon.$$

```quote
The following theorem establishes the equivalence between the fully-trained wide neural network $f_{nn}$ and the kernel regression predictor $f_{ntk}$ using the NTK. [...] Suppose $\sigma\left(z\right)=\max(0,z)$, $1/\kappa=\mathrm{poly}(1/\epsilon,\log(n/\delta))$ and $d_{1}=d_{2}=\cdots=d_{L}=m$ with $m\geq\mathrm{poly}(1/\kappa,L,1/\lambda_{0},n,\log(1/\delta))$. Then for any $\bm{x}_{te}\in\mathbb{R}^{d}$ with $\left\|\bm{x}_{te}\right\|=1$, with probability at least $1-\delta$ over the random initialization, we have

$\displaystyle\left|f_{nn}(\bm{x}_{te})-f_{ntk}(\bm{x}_{te})\right|\leq\epsilon.$
```

> [!notation]
> - $u$ — the argument of the activation function.
> - $\kappa$ — the multiplier on the network output, chosen small so that the output at initialization is close to zero.
> - $\varepsilon$ — the accuracy of the approximation.
> - $\delta$ — the probability with which the bound may fail.
> - $f_{\mathrm{nn}}$ — the prediction of the trained network on $x$ at the end of training, the network output scaled by $\kappa$.
> - $f_{\mathrm{ntk}}$ — the kernel regression predictor with the limiting neural tangent kernel.

## Proof

In the source, Appendix F: bound the perturbation of the kernel during training and integrate the difference between the two gradient flows.

## Remarks

- The source writes `\bm{H}^*` for $\Theta(X, X)$ and `\lambda_0` for its smallest eigenvalue; it also writes `\mathrm{poly}` for the polynomial dependence of the width.
- The theorem bounds one test input at a time; a union bound gives the same for finitely many inputs (Section 3).
- The width is required to grow with $n$ and with the inverse smallest eigenvalue, and the network is scaled by $\kappa$; this is not the standard parameterization at unit output scale.
- The source's Theorem 3.1, on which this result rests, needs $\min_l m_l \ge \Omega(L^6\varepsilon^{-4}\log(L/\delta))$ for the kernel at initialization to be close to its limit (Section 3).
- On [[Predicting the learned function from early training]]: For a ReLU network trained to convergence by gradient flow on the squared loss and scaled by $\kappa$, the final prediction $f_{\mathrm{nn}}(x)$ is within $\varepsilon$ of the kernel regression predictor $f_{\mathrm{ntk}}(x)$ built from the limiting neural tangent kernel on the training data and the labels, with probability at least $1-\delta$: for every requested $\varepsilon$ there is a width, tied to $\varepsilon$, $\delta$ and $\kappa$ by the theorem's hypotheses, at which the trained network's prediction on a test input is within $\varepsilon$ of the kernel regression prediction of the limiting kernel. Reading this as bearing on the open problem — which quantities at initialization fix the learned function — is this wiki's own: the source states no such question, and the predictor uses the limiting kernel rather than the empirical kernel at initialization of the finite network.
