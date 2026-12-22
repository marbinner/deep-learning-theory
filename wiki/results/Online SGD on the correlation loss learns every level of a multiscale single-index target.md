---
type: result
kind: theorem
summary: For any fixed number L of levels, online SGD on the correlation loss with all levels trained together recovers every planted filter from about the patch size to the power L minus one samples, from a favourable start.
rigor: proved
provenance: published
source: "[[bruna2026multiscale]]"
locator: "Theorem 6.1, which combines Theorems 6.21 and 6.24"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multiscale single-index model (definition)]]", "[[Planted filters of a multiscale single-index model uniform on the sphere]]", "[[Information exponent one at every level of a multiscale single-index model]]", "[[Student with the levels and activations of a multiscale single-index target]]", "[[Favourable start of a multiscale single-index model of any fixed depth]]", "[[Correlation loss]]", "[[Joint spherical online SGD on the filters of every level]]", "[[Dimension tending to infinity]]"]
shows: ["[[Weak recovery of a signal]]"]
models: ["[[Multiscale single-index model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Role of depth in feature learning]]", "[[Feature learning in deep non-linear networks]]"]
review: draft
---

Fix a number of levels $L \ge 2$. Let the target be a [[Multiscale single-index model (definition)|multiscale single-index model]] with $L$ levels and patch size $s$, on [[Isotropic Gaussian covariates|Gaussian inputs]] of dimension $d = s^L$, with [[Planted filters of a multiscale single-index model uniform on the sphere|planted filters drawn uniformly from the sphere]]. The activation has [[Information exponent one at every level of a multiscale single-index model|information exponent one]], is Lipschitz, and its derivatives up to an order that depends on $L$ exist and grow at most polynomially. Train a [[Student with the levels and activations of a multiscale single-index target|student of the same form]] on the [[correlation loss]] by [[Joint spherical online SGD on the filters of every level|online SGD on all filters at once]], with learning rate

$$\eta = \eta_0\, s^{-L/2} \;\text{ for } L > 2, \qquad \eta = \frac{\eta_0}{s \log s} \;\text{ for } L = 2 .$$

Suppose that the planted filters are typical, which holds with any probability below one that is fixed in advance, and that the student has a [[Favourable start of a multiscale single-index model of any fixed depth|favourable start]]. Then for every fixed $\delta > 0$ and every large enough $s$, with probability at least $1 - \delta$ over the samples:

- **Weak recovery.** All $L$ overlaps are above a positive constant at some step before $C s^{L-1}$ for $L > 2$, and before $C s \log^2 s$ for $L = 2$.
- **Strong recovery.** After another number of steps of the order of $s^{L/2} \log s$, every overlap is $1 - o(1)$ as $s$ grows.

The number of samples in all is of the order of $s^{L-1}$, up to logarithms. This is less than the $s^L$ entries of one input.

> [!notation]
> - $\eta_0$ — the constant of the learning rate, small enough.
> - $\delta$ — the probability of failure allowed over the samples.
> - $C$ — a constant that depends on the activation, on $L$ and on the probabilities fixed in advance, not on $s$.

```quote
Our main result establishes that online SGD over the non-linear correlation objective achieves strong recovery (ie $\min_{j}m_{j}=1-o_{d}(1)$ ) using $\widetilde{O}(d^{K-1})$ samples.

[...]

Run the nonlinear online spherical SGD recursion (247) with raw step size $\eta_{d}=\eta_{0}d^{-K/2}\upsilon_{K,d}$. Assume the initialization satisfies the favorable basin conditions [...] Then, with probability at least $1-\delta_{\rm sgd}$ over the online samples, we have:

[...]

After an additional $N_{\text{str}}=O(d^{K/2}\log d)$ samples, the overlaps reach
```

## Proof

The source proves the theorem in Section 6, in three steps.

First it replaces the student by a linear one, the inner product of the input with the outer product of the filters. The gradient then depends on the target only through the part of the target that is linear in the input. That part is a multiple of the outer product of the planted filters plus corrections. A bound on the size of the corrections alone, of the order of $s^{-1/2}$, would hide the signal, which is of the order of $s^{-(L-1)/2}$ at a random start. The source therefore expands the corrections into a finite number of rank-one terms of falling size (Theorem 3.1), and shows that each of them acts on the overlaps no more strongly than the signal does.

Second, it shows that the gradient of the non-linear student is close to that of the linear one as long as the filters stay spread over their coordinates, and that they do stay so along the whole run.

Third, it controls the noise of single samples over the whole horizon with a martingale inequality. The overlaps then grow together until all of them are constant, and contract towards one afterwards.

## Remarks

- **What part of training is covered.** The horizon runs from the favourable start to overlaps of $1 - o(1)$. The theorem does not reach an arbitrary accuracy at a fixed patch size (Remark 6.26).
- **The accuracy at the end.** The source bounds the distance of the overlaps from one by a constant times the sum of $s^{-1/2}$ and two terms that depend on the learning rate (Theorem 6.24, Eq. (384)). For $L > 2$ both terms vanish as $s$ grows. For $L = 2$ the first of them, as printed, is $\eta_0$ and does not depend on $s$. So for two levels the printed bound gives an error of the order of $\eta_0$, while the theorem states $1 - o(1)$ for every $L \ge 2$.
- **The levels are learned together.** The bounds on the horizon are for the smallest of the overlaps. All levels leave the random start at the same stage of training, because the drift of each overlap is proportional to the product of the others.
- **The probability.** A uniform start is favourable with a probability that does not depend on $s$, once all $L$ overlaps have the right sign (Corollary 6.22).
- **SGD is not the best method known for this target.** A spectral method averages the label times the input, unfolds the array into a matrix and takes singular vectors. It recovers all filters up to sign when $n$ is much larger than $s^{\lceil L/2 \rceil} \log s$ (Corollary 3.12). For two and three levels this is the same power of $s$ as for SGD, and from four levels on it is a smaller one. Whether an efficient method can do with fewer samples is open, as the source says after that corollary.
- For $L = 2$ the number of samples is the one of [[Online SGD on the squared loss learns both levels of a two-level multiscale single-index target]]. There the loss is the squared loss, and the accuracy at the end can be fixed in advance.
- The source writes the number of levels `K` and the patch size `d`; this note writes $L$ and $s$.
