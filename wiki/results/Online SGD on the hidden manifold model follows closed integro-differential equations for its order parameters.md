---
type: result
summary: Online SGD on the hidden manifold dataset is tracked, in the large-dimension limit, by closed integro-differential equations for the overlaps of the student with itself and with the teacher.
rigor: heuristic
provenance: published
source: "[[goldt2020hidden]]"
locator: "Section III.2, Eqs. (26)-(29)"
assumes: ["[[Hidden manifold model (definition)]]", "[[One-pass SGD]]"]
independent-of: [initialization]
models: ["[[Hidden manifold model]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train a two-layer [[Two-layer network|network]] with $K$ hidden units and activation $g$ by [[One-pass SGD|one-pass SGD]] on the [[Hidden manifold model (definition)|hidden manifold dataset]], whose inputs satisfy [[Inputs on a folded low-dimensional manifold]], with labels from a teacher network with $M$ hidden units and activation $\tilde{g}$ acting on the latents. Let the number of samples $n$, the input dimension $d$ and the latent dimension $D$ grow together with the ratio $\delta = D/d$ fixed. Then, in the limit in which the local fields are jointly Gaussian as in [[The hidden manifold dataset is equivalent to a noisy linear model for the local fields of a two-layer network|the Gaussian equivalence]], the teacher-student generalisation error is a function of the order parameters alone,

$$\lim_{n, D\to\infty}\varepsilon = \varepsilon(Q^{k\ell}, \mathcal{R}^{km}, T^{nm}, v^k, \tilde{v}^m),$$

and the order parameters — the student-student overlap $Q^{k\ell}$, the teacher-student overlap $\mathcal{R}^{km}$, the teacher-teacher overlap $T^{nm}$ and the second-layer weights $v^k$ — follow a closed set of integro-differential equations of motion in the scaled number of steps per sample, whose right-hand sides are Gaussian averages of the activations. Integrating the equations and substituting the order parameters into the error gives the generalisation error at all times. The derivation specialises to the case in which the mean of the folding function vanishes, the source's `a` (the source's `E f(u)`); with that mean zero the centered and uncentered local fields coincide, and the source says the case of a non-zero mean is a straightforward but lengthy generalisation.

```quote
We have derived a closed set of equations of motion that describe the dynamics of the order parameters $R^{km},\Sigma^{k\ell},W^{k\ell}$ and $v^{k}$ when the student is trained using online SGD (2). [...] Integrating the equations of motion and substituting the values of the order parameters into Eq. (26) gives the generalisation error at all times.
```

> [!notation]
> - $Q^{k\ell}$ — the student-student overlap: the similarity between the action of two student hidden units.
> - $\mathcal{R}^{km}$ — the teacher-student overlap: the similarity between the action of a student unit and of a teacher unit on the same example; the source writes it `R^{km}`, a letter the wiki reserves for the risk.
> - $T^{nm}$ — the teacher-teacher overlap: the overlap of two teacher units, constant in time.
> - $v^k$ — the second-layer weight of the $k$-th student unit.
> - $\tilde{v}^m$ — the second-layer weight of the $m$-th teacher unit.
> - $g$ — the activation function of the student, as the source writes it; $\tilde{g}$ is the teacher's (the source writes it `g̃`), and the folding function of the inputs is $\varphi$.
> - $\varepsilon$ — the teacher-student generalisation error.
> - $\delta$ — the ratio of latent to input dimension, $D/d$; the source writes it `δ`.

## Proof

In the source, Section III.2: the Gaussian equivalence of [[The hidden manifold dataset is equivalent to a noisy linear model for the local fields of a two-layer network|the GEP result]] makes the local fields jointly Gaussian at every step of online SGD, because each new example is independent of the weights; the averages over the inputs then become averages over a Gaussian, and the equations of motion of the order parameters close.

## Remarks

- The equations are integro-differential and non-linear, and the source calls a proof of their global convergence from random initial conditions an open problem; all predictions are checked against simulations rather than proved ([[goldt2020hidden]], Section III.2). The rigor of this note is accordingly heuristic.
- The teacher-student overlap is written as an integral over a density in the eigenvalues of the Gram matrix `FF^top/N` of the feature matrix, a consequence of the non-trivial input covariance of the model; in the canonical teacher-student model with i.i.d. Gaussian inputs this density is not needed ([[goldt2020hidden]], Eqs. (27)-(29)).
- The order parameters play the role that the overlaps of [[Order parameters of a teacher-student model]] play; here the teacher acts on the latent space, so the overlaps are defined through the local fields rather than directly through the weights.