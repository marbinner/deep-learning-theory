---
type: model
summary: A target built in levels, in which one filter per level turns the patches of its input into numbers, and which a convolutional network of the same depth can learn.
home: "[[Model systems]]"
prerequisites: ["[[Single-index models]]", "[[Convolutional networks]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> The multiscale single-index model is a target built from one unknown filter per level, so that learning it comes down to one overlap per level: online SGD on all levels together provably recovers the filters of any fixed number of levels under the correlation loss, and of two levels under the squared loss, from a favourable start.

A [[Single-index models|single-index model]] is a function of one projection of the input. The multiscale model repeats this step. The input is cut into patches, one projection and one non-linear function turn every patch into a number, and the same is done to the array of these numbers until a single number is left. The target is a convolutional network with one filter per layer whose patches do not overlap. [[oymak2018end]] studied such networks with a tensor method, and the two papers that analyse SGD on the model, [[bruna2026multiscale]] and [[dai2026multiscale]], credit it to them.

## Definition

![[Multiscale single-index model (definition)]]

The theory adds three assumptions. The inputs are [[Isotropic Gaussian covariates|standard Gaussian]]. The activation has [[Information exponent one at every level of a multiscale single-index model|a non-zero first Hermite coefficient]]. The planted filters are [[Planted filters of a multiscale single-index model uniform on the sphere|spread over their coordinates]]. The number of levels $L$ is fixed and the patch size $s$ tends to infinity, so the input dimension $d = s^L$ grows as a fixed power of the patch size.

The learner is usually a [[Student with the levels and activations of a multiscale single-index target|student with the same levels and activations]]. Its $Ls$ parameters are $L$ filters, and its progress is measured by the overlap of each filter with the planted one.

## Why theory uses it

**It is a target for depth.** A single-index or multi-index target is learned by a two-layer network, so it cannot say what further layers are for. Here each level of the target has a filter that a layer of the network can match. The introduction of [[bruna2026multiscale]] asks two things of such a model: that shallow networks do not suffice, and that plain gradient training of all layers does.

**It has a small state.** As long as the filters stay spread over their coordinates, training is described to leading order by one number per level, the overlap $\rho_l$. The gradient of each level's filter towards the planted one is proportional to the product of the overlaps of the other levels. At a random start all overlaps are of the order of $s^{-1/2}$, so the signal of each level is of the order of $s^{-(L-1)/2}$: every level waits for the others. This is why the number of samples grows with the number of levels.

**It is close to a known problem.** The part of the target that is linear in the input is, to leading order, a multiple of the outer product of the planted filters ([[bruna2026multiscale]], Theorem 3.1). With the identity as the activation it is exactly that, and the model becomes a relative of [[Tensor PCA]] in which one sees inputs and labels instead of a noisy tensor. Spectral methods carry over. Unfolding the average of label times input into a matrix recovers all filters, up to sign, once $n$ is much larger than $s^{\lceil L/2 \rceil} \log s$ ([[bruna2026multiscale]], Corollary 3.12).

## What it reproduces

**All layers of a deep network learn together by SGD.** Two theorems cover online SGD from a favourable start, with no layer trained before another. They differ in the loss.

| | Correlation loss | Squared loss |
|---|---|---|
| Source | [[bruna2026multiscale]] | [[dai2026multiscale]] |
| Levels $L$ | any fixed number, at least two | two |
| Samples until every overlap is a constant | of the order of $s^{L-1}$; for $L = 2$, $s \log^2 s$ | of the order of $s \log^2 s$ |
| Further samples | of the order of $s^{L/2} \log s$ | of the order of $s \log(1/\varepsilon)$ |
| Overlaps at the end | $1 - o(1)$ as $s$ grows; for $L = 2$ see the remarks of the theorem | $1 - \varepsilon$ for any small fixed $\varepsilon$ |
| Learning rate | $s^{-L/2}$ up to a constant, one rate for the whole run; for $L = 2$ divided by $\log s$ | $1/(s \log s)$ up to a constant, then $1/s$ |
| Start | overlaps with the right signs and of the usual size, filters spread out | the same |
| Activation | Lipschitz, with a number of derivatives that depends on $L$ | bounded derivatives; bounded itself at the upper level |
| What stops the proof from going further | the number of levels is fixed while $s$ grows | for $L > 2$ the known bounds do not fix the sign of the drift |

> [!notation]
> - $\varepsilon$ — in the table, the distance from one that is asked of the overlaps at the end.

![[Online SGD on the correlation loss learns every level of a multiscale single-index target]]

![[Online SGD on the squared loss learns both levels of a two-level multiscale single-index target]]

**Why the loss matters.** The squared loss is the correlation loss plus the average of the squared output of the student. The gradient of this extra term does not know the target. At a random start it is of the order of $s^{-1/2}$, while the signal is of the order of $s^{-(L-1)/2}$. The two are of the same size for two levels, and the signal is the smaller one for more. That is an estimate and not a proof of failure ([[bruna2026multiscale]], Section 7, and [[dai2026multiscale]], Section 4). The simulations agree with it.

![[Beyond two levels the squared loss recovers a multiscale single-index target less often than the correlation loss]]

**Shallow networks do not approximate it well.** Under two conditions on the target's Hermite expansion, no two-layer network of a width below a large power of the patch size comes within a small fixed error. The bound is about what such networks can represent, not about what they learn.

![[Two-layer networks of polynomial width miss a multiscale single-index target]]

## What it leaves out

**More than one feature per level.** There is one filter in each layer, so nothing is said about how a layer divides many features among its units, or learns them one after another.

**A learner that does not know the structure.** The student has the target's patches, number of levels and activations. How a network finds the patches, or copes with too many layers or units, is not covered.

**Overlapping patches.** Each level has a scale of its own, and the stride equals the filter length. [[bruna2026multiscale]] calls this an important limitation and names residual networks and transformers as architectures without such a separation (Section 8).

**Many levels.** The results fix the number of levels and let the patch size grow. Real networks have small filters and many layers. [[bruna2026multiscale]] names that regime as open, because the arguments that treat each level's input as nearly Gaussian fail there (Section 8).

**Harder activations.** When the first Hermite coefficient of the activation is zero the start gives no first-order signal. In a simulation with two levels and the second Hermite polynomial, training made no significant progress ([[dai2026multiscale]], Appendix A, Figure 4).

**The squared loss with three or more levels.** No theorem covers it, for success or for failure. [[bruna2026multiscale]] expects that starting from constant overlaps, reached with the correlation loss, the squared loss would finish the task for any number of levels, and leaves this for later work (Remark 6.26).

**A typical start.** The theorems need all overlaps to start positive. A uniform start gives this with a probability of $2^{-L}$, which is constant in the patch size and falls with the number of levels.

The [[Random hierarchy model]] is the other model system with levels that this wiki describes. Its inputs are sequences of symbols and its target is a class label, and a deep network provably learns it when its layers are trained one after another.
