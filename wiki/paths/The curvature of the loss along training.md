---
type: path
summary: "The Hessian spectrum, progressive sharpening, the edge of stability and the catapult."
prerequisites: []
review: draft
---

For a reader who trains networks with a learning rate and has seen its stability threshold, and who wants to know what the curvature of the loss — the Hessian of the training loss — actually does during training. At the end they will know the measured shape of the Hessian spectrum of a trained network and its largest eigenvalue, the sharpness; why full-batch training carries the sharpness up to two over the learning rate and keeps it hovering there; the explanations of that regime and the solvable models in which parts of it are proved; the catapult of a learning rate set above the threshold at initialization; what changes under stochastic gradient descent; and the open problem of proving the mechanism for practical architectures.

## Steps

1. [[Gradient descent]]: the basic iteration and its stability threshold, the value two over the step size above which a step diverges along the direction of greatest curvature — the threshold every page after the second is measured against.
2. [[Sharpness]]: the name this wiki gives to the largest eigenvalue of the Hessian of the training loss, the quantity a step size has to respect, and the exact quadratic calculation that fixes the threshold $2/\eta$.
3. [[Loss landscape]]: the geometry of the training objective as a whole, the setting in which curvature at one point is only one reading of the landscape.
4. [[Hessian spectrum]]: the measured shape of the whole Hessian of a trained network — a dense bulk of eigenvalues near zero with a few large outliers — and what the sources attribute the outliers to.
5. [[Progressive sharpening]]: for as long as full-batch training is stable the sharpness tends to rise throughout training, until it reaches the threshold; the first proof the wiki records is for a two-layer linear network.
6. [[Edge of stability]]: once the sharpness reaches $2/\eta$ the full-batch iterates hover right at or just above that value while the training loss keeps falling over long timescales, across architectures and tasks; stochastic gradient descent behaves differently.
7. [[Self-stabilization]]: the mechanism behind the hovering — the cubic term of the loss that the quadratic approximation leaves out pushes the iterates back in the direction that lowers the sharpness — turned into a proof under assumptions, and related to two further explanations proved for other algorithms or settings, which the source leaves unreconciled.
8. [[Quadratic models of training]]: the models in which the curvature itself moves, in which progressive sharpening is proved for two-dimensional quadratic objectives, together with the proof that the largest eigenvalue settles at a value a small gap below the threshold that the source computes explicitly, and in which the catapult appears.
9. [[Catapult mechanism]]: the other side of the same threshold — a learning rate above the stability threshold of the initial curvature makes the loss spike while the curvature falls, and training then converges to a minimum flatter than the lazy phase would give, flatter as measured by the top kernel eigenvalue; proved for a one-hidden-layer linear network.
10. [[Catapult phase]]: the band of learning rates the mechanism produces, its two edges, what the newer solvable model proves about its shape, and the reported link between the number of spikes and generalization.
11. [[Linear stability of minima under SGD]]: what becomes of the threshold under minibatches — the exact mean-square stability threshold at an interpolating minimum, set by the per-sample curvatures and the batch size, and never above the full-batch value.
12. [[Mechanism of the edge of stability]]: the open problem the path leads to — proving progressive sharpening and self-stabilization from checkable conditions for architectures and losses trained in practice, and what each partial result leaves out.
