---
type: result
summary: On the hidden manifold dataset the local fields of a two-layer network are jointly Gaussian as the dimension grows, the data matrix is equivalent to a noisy linear model for them, and the source proves this up to fourth order.
rigor: heuristic
provenance: published
source: "[[goldt2020hidden]]"
locator: "Property III.1, Eq. (23)"
assumes: ["[[Hidden manifold model (definition)]]"]
independent-of: [initialization]
models: ["[[Hidden manifold model]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Draw the inputs of the [[Hidden manifold model (definition)|hidden manifold dataset]], as in [[Inputs on a folded low-dimensional manifold]]: $x^\mu = \varphi(F q^\mu/\sqrt{D})$, with a feature matrix $F \in \mathbb{R}^{D \times d}$ and i.i.d. standard normal latents $q^\mu \in \mathbb{R}^D$. Let the input dimension $d$ and the latent dimension $D$ grow together with $\delta = D/d$ fixed, let the numbers $K$ and $M$ of hidden units of the student and of the teacher stay finite, and let the weights of a two-layer student network and of the feature matrix satisfy the balance condition of the source, Eq. (14): every sum of products of $p$ student weights and $q$ feature-matrix entries, rescaled by $1/\sqrt{d}$, stays of order one. Then the pre-activations on which the hidden units act — the local fields of the student's hidden units and, for the labels, of the teacher's — are jointly Gaussian, with means and covariances assembled from order parameters and the three moments of the folding function at a standard normal argument $u$,

$$\mu_0 = \langle \varphi(u)\rangle, \qquad \mu_1 = \langle u\, \varphi(u)\rangle, \qquad \mu_2 = \langle \varphi(u)^2\rangle.$$

As a consequence, as far as the local fields are concerned, the data matrix can be replaced by the noisy linear model

$$\tilde{X} \simeq \mu_0\,\mathbf{1} + \mu_1\, C F + (\mu_2 - \mu_0^2 - \mu_1^2)\,Z,$$

with $C$ the matrix whose rows are the latents and $Z$ an i.i.d. standard Gaussian noise matrix: the non-Gaussian, correlated inputs behave, for the local fields, like a linear model with Gaussian noise.

```quote
Gaussian Equivalence Property (GEP) In the asymptotic limit when $N\to\infty$, $D\to\infty$, with $K,M$ and the ratio $D/N$ finite, and under the assumption (14), $\{\lambda^{k}\}$ and $\{\nu^{m}\}$ are $K+M$ jointly Gaussian variables, [...] The GEP can be seen as a central limit theorem for sums of weakly correlated random variables [...] we can replace the data matrix ${\bm{X}}=f\left(\nicefrac{{{\bm{C}}{\bm{F}}}}{{\sqrt{D}}}\right)$ with the matrix
```

> [!notation]
> - $\mu_0$ — the mean of the folding function at a standard normal argument.
> - $\mu_1$ — the size of the linear part of the folding function at a standard normal argument.
> - $\mu_2$ — the second moment of the folding function at a standard normal argument.
> - $u$ — a standard normal variable, the argument at which the moments of the folding function are evaluated.
> - $Z$ — the i.i.d. standard Gaussian noise matrix of the equivalent linear model.
> - $C$ — the matrix whose rows are the latent vectors $q^\mu$.
> - $\delta$ — the ratio of latent to input dimension, $D/d$; the source writes it `δ`.

## Derivation

In the source, Section III.1 with methods from statistical physics: the moments of the local fields are computed in the thermodynamic limit from the Gaussian latents, the first four to be those of Gaussian variables, and the balance condition controls the alignments of the student weights with the feature matrix. The source derives the property up to fourth-order moments and leaves "the daunting higher order moments for a future formal proof of the GEP" (Appendix A.2), so the general case is not proved in the source.

## Remarks

- The property does not require the feature matrix $F$ to be random: it holds for deterministic or learnt matrices, such as Hadamard and Fourier matrices, as long as the balance condition and the normalisation of Eqs. (13) and (14) hold ([[goldt2020hidden]], Sections III.1 and IV.2).
- The property is a statement about the inputs and the local fields only; it does not restrict how the examples are trained on. The source uses it to derive closed integro-differential equations for the order parameters of online learning and for the generalisation error at all times (Section III.2), specialising to the case $\mu_0 = 0$; separately, the source calls a rigorous derivation of the asymptotic error open, because global convergence of the equations of motion is not proved.
- The balance condition is the source's own and the wiki states no condition of its own for it; the result names it in the text and does not assume a wiki condition.
- The labels act on the latent coordinates $q^\mu$, not on the inputs $x^\mu$, so the Gaussian equivalence is a statement about the input side of the model ([[goldt2020hidden]], Section II).