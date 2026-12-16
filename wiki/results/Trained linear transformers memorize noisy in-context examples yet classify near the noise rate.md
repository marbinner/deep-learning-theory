---
type: result
summary: A convex linear transformer trained on Gaussian-mixture classification tasks memorizes label-flipped in-context examples while classifying a fresh query at an error close to the test-time flip rate, when the flip rate is near one half.
rigor: proved
kind: theorem
provenance: published
source: "[[frei2024trained]]"
locator: "Theorem 4.2"
assumes: ["[[Class-conditional Gaussian mixture in-context classification]]", "[[Label-flipped class-conditional Gaussian test prompt]]", "[[Convex linear transformer for in-context classification]]", "[[Logistic or exponential loss on the query label]]", "[[High-dimensional Gaussian mixture pretraining regime]]", "[[Gradient descent with a constant step on the convex linear transformer]]"]
proof-uses: ["[[Gradient descent on the convex linear transformer converges in direction to the max-margin solution]]"]
independent-of: [initialization]
models: ["[[Linear attention model]]", "[[Gaussian mixture classification]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Under the conditions of [[Class-conditional Gaussian mixture in-context classification]], [[Label-flipped class-conditional Gaussian test prompt]], [[Convex linear transformer for in-context classification]], [[Logistic or exponential loss on the query label]], [[High-dimensional Gaussian mixture pretraining regime]] and [[Gradient descent with a constant step on the convex linear transformer]], let the flip probability satisfy $\rho=1/2-\kappa$ with $\kappa\in(0,1/2)$ an absolute constant, let $\Lambda=I_d$ and let $\gamma=(c_T\wedge1)/\log^2(2T^2/\delta)$ for a constant $c_T>0$. Then there are absolute constants $C>1$ and $c>0$ depending only on $\kappa$ such that, with probability at least $1-10\delta$ over the pretraining tasks, for a fresh test prompt of length $M$:

1. the probability that the transformer misclassifies any in-context example is at most
   $$4M\exp\!\left(-\frac{c\gamma\sqrt{d}}{\sqrt{M}}\right)+8M\exp\!\left(-\frac{c\gamma d}{M(\tilde r^2\vee\tilde r)}\right);$$
2. the probability that it misclassifies a fresh query is at most
   $$\rho+2\exp(-cM)+2\exp(-c\gamma\sqrt{d})+4\exp(-c\gamma\tilde r)+2\exp\!\left(-\frac{c\gamma M^{1/2}\tilde r^2}{\sqrt{d}}\right),$$
   where $\rho$ is the test-time label-flip probability.

The first bound says the transformer memorizes the observed labels of the in-context examples, including flipped ones, while the second says its error on a fresh query is close to the noise rate. This is the paper's benign overfitting in context.

```quote
Assume $\Lambda=I$ and let $\delta\in(0,1)$ be arbitrary. Suppose $p=1/2-c_{p}$ where $c_{p}\in(0,1/2)$ is an absolute constant. There are absolute constants $C>1$, $c>0$ depending only on $c_{p}$ such that if assumptions (A1) through (A3) hold,
then the following holds. With probability at least $1-10\delta$ over the draws of $\{\mu_{\tau},(x_{\tau,i},y_{\tau,i})_{i=1}^{N+1}\}_{\tau=1}^{B}$, for all $\tau\in[B]$, when sampling a new task $\{\mu,(x_{i},y_{i})_{i=1}^{M+1}\}$, the max-margin solution (3.3) satisfies,

- •

In-context training examples are memorized: for $\rho:=\frac{c_{B}\wedge 1}{\log^{2}(2B^{2}/\delta)}$,

$\displaystyle\qquad\mathbb{P}_{(x_{i},y_{i})_{i=1}^{M},\ \mu}\left(\exists k\in[M]\ \text{ s.t.}\ \mathrm{sign}(\widehat{y}(E(x_{k});W_{\mathsf{MM}}))\neq y_{k}\right)$

$\displaystyle\leq 4M\exp\left(-\frac{c\rho\sqrt{d}}{\sqrt{M}}\right)+8M\exp\left(-\frac{c\rho d}{M(\tilde{R}^{2}\vee\tilde{R})}\right).$

- •

In-context test example achieves test error close to the noise rate:

$\displaystyle\qquad\mathbb{P}_{(x_{i},y_{i})_{i=1}^{M+1},\ \mu}\big(\mathrm{sign}(\widehat{y}(E(x_{M+1});W_{\mathsf{MM}}))\neq y_{M+1}\big)$

$\displaystyle\leq p+2\exp(-cM)+2\exp\left(-c\rho\sqrt{d}\right)+4\exp\left(-c\rho\tilde{R}\right)+2\exp\left(-\frac{c\rho M^{1/2}\tilde{R}^{2}}{\sqrt{d}}\right),$
```

> [!notation]
> - $\Lambda$ — the positive-definite covariance matrix of the input noise of each task; the source writes it `Lambda`.
> - $\gamma$ — the source's task-complexity parameter, written differently here because $\rho$ names the label-flip probability; for the high-dimensional regime this note uses $\gamma$ as the small positive constant in the bounds.
> - $\kappa$ — the absolute constant in $\rho=1/2-\kappa$; the source writes it `c_p`.
> - $c$ — the absolute constant in the exponential error bounds.

## Proof

The source proves Theorem 4.2 in Appendix D. It first characterizes the direction of gradient descent as the max-margin solution of Eq. (3.3) and bounds its trace and Frobenius norm (Lemmas B.1 and C.1–C.6), then uses these to prove that every in-context example has positive score under its observed label (memorization) and that a fresh query has error at most the noise rate plus exponentially small terms (Appendix D).

## Remarks

- The noise result is in the high-noise regime $\rho$ near $1/2$, not at a small noise rate. It says the transformer fits the noisy in-context labels while averaging over enough examples to keep the query error near the noise rate.
- The model is a convex linear transformer with one layer, pretrained without label noise; the paper leaves noisy pretraining and more general architectures open (Section 6). It has no multiple demonstrators or annotator reliability variables.
- The bound on memorization is over the random task and prompt; the test error is bounded relative to the displayed query label, so a term of order $\rho$ is unavoidable for a predictor of the observed label.
