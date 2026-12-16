---
type: open-problem
summary: "When several Hessian eigenvalues cross the stability threshold together, which directions grow and which stabilize one another?"
home: "[[Open problems]]"
prerequisites: ["[[Edge of stability]]", "[[Self-stabilization]]", "[[Central flow]]"]
status: open
review: draft
---

> [!open]
> When several Hessian eigenvalues reach the stability threshold $2/\eta$ during gradient descent training, what determines the dynamics inside their eigenspace — which directions oscillate, how the oscillations of one direction affect those of another, and what the covariance of the oscillations is — and can this be derived from conditions on the loss rather than assumed?

## The question

No source states this as a single conjecture with a precise statement. The hub's formulation asks: "When several Hessian eigenvalues cross the stability threshold together, which directions grow and which stabilize one another?" What the sources leave open, made precise, is threefold.

1. **The fine-grained dynamics.** With $k>1$ Hessian eigenvalues at $2/\eta$, the oscillations do not decouple into $k$ one-dimensional systems. [[cohen2025understanding]] writes that the dynamics "do not decouple into $k$ independent systems, and instead involve $O(k^{2})$ mutually interacting quantities, yielding complex and often chaotic behavior," and that a fine-grained analysis "may not be necessary." What is missing is any derivation of the oscillation pattern — which directions the iterates move along, and how the amplitude in each direction evolves — from conditions on the loss. The single-eigenvalue case has such a derivation, the two-dimensional self-stabilization system of [[damian2023self]]; no source gives the analogous system for several eigenvalues beyond the formal one of [[berthier2026multiple]], and no source states what the chaotic behaviour consists of or whether it matters.
2. **The covariance of the oscillations.** The central flow replaces the unknown oscillations by their covariance $\Sigma(t)$, and in its general case $\Sigma(t)$ is defined implicitly, as the solution of a semidefinite complementarity problem over the [[Critical subspace of the sharpness|critical subspace]] ([[The strength of the central flow at several unstable eigenvalues solves a semidefinite complementarity problem]]). The source checks this against the measured oscillation variances of the single Vision Transformer trajectory of its Figures 10 and 11; what is open, as far as this page can tell, is how the covariance depends on the geometry of the loss inside the critical subspace.
3. **Entry and exit.** Eigenvalues enter and leave the threshold as training proceeds. [[cohen2021gradient]] reports that the top few eigenvalues each rise and then plateau near $2/\eta$ ([[The top few Hessian eigenvalues each rise and then plateau near the threshold]]); [[berthier2026multiple]] reports that with one eigenvalue at the threshold the self-stabilization system settles to its fixed point, while when a second eigenvalue reaches the threshold the fixed-point equation generically has no rank-one solution, so the fluctuations stop decaying and persist at a larger amplitude rather than settling. What decides which eigenvalues join the critical subspace, in what order, and whether the enlarged subspace is stable under the dynamics is not derived anywhere.

## What is known

As far as these sources go, the phenomenon is observed, and the threshold and the eigenspace are identified.

![[The top few Hessian eigenvalues each rise and then plateau near the threshold]]

When several eigenvalues sit at $2/\eta$ the individual eigenvectors are not identifiable and only the eigenspace is, and the oscillations are modelled as living inside it ([[cohen2025understanding]]).

![[Critical subspace of the sharpness]]

![[The oscillations stay in the span of the critical eigenvectors]]

The macroscopic account these sources give is the central flow with an SDCP strength.

![[The strength of the central flow at several unstable eigenvalues solves a semidefinite complementarity problem]]

The flow keeps every eigenvalue that the gradient flow would raise from rising above $2/\eta$ — often holding it exactly there; its $\Sigma(t)$ is supported in the critical subspace by the assumption above, so its rank is at most the number of eigenvalues at the threshold, and its eigenvalues match the measured oscillation variances even when the oscillations themselves look erratic ([[cohen2025understanding]], its Figures 10 and 11, on a Vision Transformer with three eigenvalues at the threshold). The derivation is heuristic: it assumes [[The oscillations stay in the span of the critical eigenvectors]] and justifies it by the success of the experiments, and the full-rank condition on $\beta(w)$ is observed rather than proved.

The fine-grained answer that exists is formal. [[berthier2026multiple]] derives a self-stabilization system on the critical subspace of arbitrary dimension as the intermediate-timescale limit of gradient descent in a sharp-valley loss $f=g+\varepsilon h$ as the inverse sharpness of the valley $\varepsilon$ tends to zero:

![[Gradient descent in a sharp valley converges formally to the central flow]]

The source shows that with one eigenvalue at the threshold the system has a fixed point, and reports that the dynamics are observed to approach it, while with several the fixed-point equation generically has no rank-one solution, so the outer product $a_{1}a_{1}^{\top}$ of the component of the oscillation in the critical subspace must keep evolving, with average $\widetilde{\Sigma}$, and the fluctuations persist at the larger amplitude of Figure 8; it reports this pattern both on a toy example and in the top eigenvalues of a trained MLP, where the amplitude of the fluctuations stops decreasing when a second eigenvalue reaches the threshold and stabilizes at a larger value (its Figure 8). The derivation assumes the sharp-valley decomposition of the loss and that the rescaled trajectory stays in the stable valley, and the source calls all its results conjectures with strong supporting evidence rather than theorems; it leaves the structure of the loss of neural networks that makes the mechanism hold an open problem.

The single-eigenvalue theory is on [[Mechanism of the edge of stability]]: [[damian2023self]] proves its tracking theorem under the five assumptions of its Section 3 — progressive sharpening along the constrained trajectory, a single unstable eigenvalue with an eigengap (its second Hessian eigenvalue below $c/\eta$ for an absolute constant $c<2$), bounds on the third and fourth derivatives of the loss, and non-worst-case conditions orthogonal to the top eigenvector — and reports that the dynamics with several unstable eigenvalues are more chaotic, leaving them to future work.

> [!notation]
> - $c$ — the absolute constant of [[damian2023self]]'s eigengap assumption: below it times $1/\eta$ the second Hessian eigenvalue must stay.
> - $a_{1}$ — the component of the oscillation in the critical subspace: the projection of the displacement $x_{1}$ of [[berthier2026multiple]] onto that subspace is $(-1)^{t_{1}}a_{1}$; $a_{1}a_{1}^{\top}$ is the outer product whose persistent evolution the self-stabilization system keeps when no rank-one fixed point exists.

## What a solution would have to show

Nothing in these sources states what a solution would have to show. What this page takes it to be is the following: say what happens inside the critical subspace when several eigenvalues are at the threshold, in a setting that includes a network objective rather than a model loss.

1. From conditions on the loss — its third derivative along and across the critical subspace, in the spirit of [[Gradient of the sharpness is the third derivative along the top eigenvector]] — derive the evolution of the oscillation covariance, or of the displacement itself, at timescales finer than the central flow: which directions grow, which are stabilized by the others, and what the covariance converges to.
2. State when the covariance predicted by the SDCP of [[The strength of the central flow at several unstable eigenvalues solves a semidefinite complementarity problem]] is the covariance that gradient descent actually has, and what replaces it when the full-rank condition fails or the loss is sub- or super-quadratic along some directions of the subspace — the failure mode [[cohen2025understanding]] documents for one eigenvalue and expects to be richer with several.
3. Explain the observed phenomenology that no source derives: the growth and persistence of the fluctuations when a second eigenvalue joins the threshold ([[berthier2026multiple]], its Figure 8), and the rank of $\Sigma(t)$ growing with the number of eigenvalues at the threshold ([[cohen2025understanding]], its Figure 10).

An experiment would have to find, on a named architecture and loss, a covariance that matches the measured oscillation covariances across runs in which the number of eigenvalues at the threshold changes; the source checks its predictions on one Vision Transformer trajectory that passes through one, then two, then three eigenvalues at the threshold (its Figures 10 and 11), and on small networks and datasets because discretizing the flows is costly.

## Approaches tried

- **[[cohen2021gradient]]: measure.** Tracks the top six Hessian eigenvalues during training and finds each rise and plateau near $2/\eta$, above it for every eigenvalue under the squared loss and below it for some under cross-entropy. It reports the eigenvalue curves only: not the directions of the oscillations, nor their covariance.
- **[[damian2023self]: one direction.** Proves that gradient descent tracks projected gradient descent under five assumptions of its Section 3, among them a single unstable eigenvalue with an eigengap (its second Hessian eigenvalue below $c/\eta$ for an absolute constant $c<2$), and reports the dynamics with several unstable eigenvalues to be more chaotic, without analysing them; the multi-eigenvalue case is left to future work.
- **[[cohen2025understanding]: time-average and complementarity.** Drops the fine-grained analysis and characterizes the macroscopic trajectory: the central flow, whose strength $\Sigma(t)$ solves an SDCP over the critical subspace. It shows the rank of $\Sigma(t)$ tracks the number of eigenvalues at the threshold and its eigenvalues the oscillation variances, on small networks. It stops at the covariance level: the derivation assumes the oscillations stay in the critical subspace, the flow is not proved to approximate the iterates, and the sub- and super-quadratic failure mode with several eigenvalues is named but not analysed.
- **[[berthier2026multiple]: multiple scales in a perturbative regime.** Derives formally the central flow and, at the intermediate timescale, the self-stabilization system on a critical subspace of arbitrary dimension, showing that with several eigenvalues the fluctuations are persistent because a fixed point generically does not exist. It stops at the formal level: the derivation assumes the sharp-valley decomposition and convergence of the rescaled iterates, and the source conjectures that a transversal perturbation is needed for the prediction to hold.
- **[[cohen2025understanding]], Appendix C.2: the cubic model fails.** Where the loss along the top Hessian eigenvector is not well modelled by its cubic Taylor expansion, as the source shows for one unstable eigenvalue, the central flow applies the wrong strength of implicit sharpness regularization and the error accumulates over the long run; the source expects the loss to be sub-quadratic along some directions and super-quadratic along others when several eigenvalues are unstable, and calls extending [[damian2023self]]'s correction to that setting interesting future work.