---
type: result
aliases: ["At the target's width gradient descent on a two-layer ReLU network ends at a spurious minimum from about a quarter of its starts, and one more unit removes it"]
summary: "Fitting a sum of 10 orthonormal ReLU units with gradient descent on the population loss, a network of 10 units ends at a spurious local minimum from 11 of 40 starts, and networks of 11 and 12 units from none."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: spurious-minima-two-layer-relu
assumes: ["[[Isotropic Gaussian covariates]]", "[[Realizable target of a two-layer ReLU network]]", "[[Two-layer ReLU network with a unit readout]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Gaussian initialization of the hidden weights scaled by the target width]]"]
supports: ["[[Mild over-parameterization removes spurious local minima in two-layer ReLU networks]]", "[[Gradient descent often converges to spurious local minima in two-layer ReLU networks]]"]
uses: ["[[Spurious local minimum]]"]
models: ["[[Two-layer network]]"]
about: ["[[Loss landscape]]", "[[Overparameterization]]"]
review: draft
---

Take [[Isotropic Gaussian covariates|standard Gaussian inputs]] in dimension $d = 10$ and the [[Realizable target of a two-layer ReLU network|target]] $\sum_{j=1}^{q} \max(v_j^\top x, 0)$ with $q = 10$ units whose weight vectors $v_j$ are the standard basis vectors. Fit it with a [[Two-layer ReLU network with a unit readout|two-layer ReLU network with a unit readout]] of $m$ units, by [[Gradient descent (definition)|gradient descent]] with step size $0.1$ on the [[Squared loss|squared loss]] taken over the whole input distribution. Start each run from [[Gaussian initialization of the hidden weights scaled by the target width|independent normal weights of variance $1/q$]].

With $m = q = 10$, $11$ of $40$ starts end at a [[Spurious local minimum|spurious local minimum]]. That is a share of $0.275$, against the $34.6\%$ of $1000$ runs that the source reports for the same sizes. All $11$ end at the same loss, $0.0187$, and the smallest eigenvalue of the Hessian there is $0.032$, so these are minima and not saddles. With $m = 11$ and with $m = 12$, all $40$ starts reach a loss below $10^{-3}$. Every run is decided one way or the other.

## Method

The experiment is `spurious-minima-two-layer-relu`. Its findings, with the bounds that this note states, are:

- the share of spurious ends at $m = 10$, within $0.15$ of the source's $0.346$;
- the least of the smallest Hessian eigenvalues over those ends, at least $0.01$;
- the largest and the smallest loss over them, each within $0.0005$ of $0.0187$;
- the numbers of spurious ends at $m = 11$ and $m = 12$, zero;
- the number of undecided runs, zero.

The loss is half the expected squared difference between the network and the target. It is computed exactly from the closed form of the expected product of two ReLU units of a Gaussian input. Its gradient is the closed form given in [[safran2018spurious]] (Eq. (8)), and no sample is drawn. The step size, the starting distribution and the threshold $10^{-3}$ below which a run counts as reaching a global minimum are the source's (Section 3).

The loss is computed every $50$ steps and checked never to rise, so a run that falls below the threshold cannot end above it. A run ends at a spurious point when the gradient with respect to every unit's weight vector has norm below $10^{-6}$ while the loss is above $10^{-3}$. There the Hessian is computed by central differences of the gradient, with step $10^{-5}$. Its smallest eigenvalue is found to within $10^{-6}$ by bisection on whether the Hessian less a multiple of the identity has a Cholesky factor. Each width has $40$ starts (seeds $1000$ to $1039$). A run that does neither within $30000$ steps would count as undecided.

## Remarks

- This reruns, at one pair of sizes and with $40$ starts instead of $1000$, the experiment of [[Gradient descent often converges to spurious local minima in two-layer ReLU networks]]. The source reports $34.6\%$ of runs at $q = m = 10$, $0.1\%$ at $m = 11$ and none at $m \ge q + 2$, and $40$ starts cannot tell $0.1\%$ from zero. The smallest Hessian eigenvalue agrees with the source's average of $0.03$ at this size. The loss is below the source's average of $0.022$ there, which may average several distinct minima.
- The stopping rule differs from the source's: a run stops once its loss is below $10^{-3}$ rather than when its gradient is below $10^{-9}$. The source sets runs below that loss aside as near a global minimum, so the count of spurious ends is the same.
- A positive smallest eigenvalue of a finite-difference Hessian at a point of gradient below $10^{-6}$ is numerical evidence of a strict local minimum nearby, not the certificate that the source computes with rigorous bounds on the gradient, the Hessian and the remainder.
