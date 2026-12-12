---
type: concept
summary: "Large learning rates that first increase the loss and then settle in a flatter region."
home: "[[Training dynamics]]"
prerequisites: ["[[Gradient descent]]", "[[Sharpness]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Between the critical learning rate $2/\lambda_0$ set by the curvature at initialization and a maximum learning rate a few times larger, a wide network trained with a large learning rate shows a short spike in the loss while its curvature falls, then converges to a flatter minimum than the lazy phase would give — the catapult phase, named by [[lewkowycz2020large]] for a one-hidden-layer linear network and proved for the neural quadratic model of a shallow ReLU network by [[zhu2024quadratic]].
**The catapult phase** is the band of learning rates, above the stability threshold of the initial curvature, on which training first diverges locally and then converges to a flatter solution. The [[Catapult mechanism|mechanism]] that does this is the fall of the curvature under the growing error; this page is about the phase itself: where its lower edge $2/\lambda_0$ comes from, where its upper edge is, what the network does inside the band, and what is proved and what is only observed there. The lower edge is the critical learning rate $\eta_{\mathrm{crit}} = 2/\lambda_{\max}(H_{\mathcal L}(w_0))$ of [[zhu2024quadratic]], the stability threshold of the top Hessian eigenvalue read backwards; the upper edge is a maximum learning rate $\eta_{\max}$ that the solvable models place at $4/\lambda_0$ and that ReLU networks reach at a larger value, about $12/\lambda_0$ empirically ([[lewkowycz2020large]]) and about $6\eta_{\mathrm{crit}}$ in the experiments of [[zhu2024catapults]]. Inside the band the phase has a shape that the two later papers make precise: the loss spikes in the top eigenspace of the [[Neural tangent kernel (definition)|tangent kernel]] while the rest of the loss keeps falling, each spike drops the spectral norm of the kernel, and — the part that connects the phase to generalization — the number of spikes tracks a better test loss and a closer alignment with the true predictor's [[Average gradient outer product (definition)|average gradient outer product]]. The phase matters because it is the regime that infinite-width, lazy theory cannot reach: above $2/\lambda_0$ the kernel is no longer constant, the linearization breaks down, and the network reaches a minimum of lower curvature than the lazy phase, which [[zhu2024quadratic]] and [[zhu2024catapults]] report comes with better generalization above the critical learning rate. The theory is proved for a solvable quadratic model and a one-hidden-layer linear network; for deep networks the shape of the phase and its link to generalization are empirical.

## Intuition

A step of [[Gradient descent (definition)|gradient descent]] on a direction of curvature $\lambda$ is stable when $\eta\lambda < 2$ and diverges above it ([[Gradient descent diverges on a quadratic above the stability threshold]]). At initialization the curvature of the loss is what it is, and the learning rate is fixed before training. If $\eta$ is below the critical learning rate $2/\lambda_0$ — twice the inverse of the top eigenvalue of the curvature at initialization — the run is stable from the start: the network behaves as its linearization, the [[Neural tangent kernel (definition)|tangent kernel]] stays constant in the infinite-width limit, and this is the [[Lazy training|lazy phase]]. The critical learning rate is the same threshold the [[Edge of stability]] is measured against, read the other way: there the run starts below $2/\eta$ and the sharpness climbs towards it, here the run starts above $2/\lambda_0$ and the dynamics carry the curvature down through it.

Above $2/\lambda_0$ the instability acts on the whole network, and what saves the run is that the instability is not free. The error grows fastest along the top eigendirection of the kernel, and the updates of the kernel are driven by the square of the output, so as the error grows the curvature is pushed down. The loss rises while this happens — the spike — until the curvature has fallen below $2/\eta$, at which point the dynamics turn stable and the error shrinks to zero. The minimum reached is flatter, measured by the top kernel eigenvalue, than the one the lazy phase reaches, because the run has been carried down from above the threshold rather than up to it. The whole excursion lasts about $\log$ of the width steps, which is why the spike is short: fewer than ten steps in the experiments of [[lewkowycz2020large]].

Two edges frame the band. Below $2/\lambda_0$ nothing moves and training is linear. Above the maximum learning rate $\eta_{\max}$ the curvature updates turn positive and both the loss and the curvature diverge; the solvable models place $\eta_{\max}$ at $4/\lambda_0$, and ReLU networks tolerate a larger value. The band between is narrow, and the consistent finding of [[zhu2024quadratic]] and [[zhu2024catapults]] is that the best generalization sits inside it, above the critical learning rate.

## The smallest model that shows it

The smallest model in which the catapult phase is exact and non-trivial is the [[Neural quadratic model (definition)|neural quadratic model]] of [[zhu2024quadratic]]: the second-order Taylor expansion of a two-layer fully connected ReLU network of width $m$ around its initialization, trained with the [[Squared loss|squared loss]] by full-batch [[Gradient descent (definition)|gradient descent]] at fixed step size $\eta$. It sits one rung above the model of [[Catapult mechanism]] — that page's one-hidden-layer linear network is the special case with the linear feature term zero — and it is the smallest model that is non-linear in its parameters yet solvable, so it shows the catapult that the linear model can only approximate. The width is taken much larger than the data, $m \gg \max\{d, n\}$ ([[Width much larger than the data]]), the inputs and labels are bounded, and on a single training example the phase is proved in [[The neural quadratic model shows the catapult on one training example]].

The model has three learning-rate regimes, exactly as the linear network does: monotone convergence below the critical learning rate, a catapult phase between it and the maximum, and divergence above. What the quadratic model adds is the multi-example case, where the spike is shown to occur in the top eigendirection of the tangent kernel and not in the others ([[The neural quadratic model shows the catapult on several one-dimensional examples]]), which is the proved version of what [[zhu2024catapults]] observe for networks.

## Formal statement

The phase on one training example, with its three regimes and the height of the spike:

![[The neural quadratic model shows the catapult on one training example]]

The phase on several one-dimensional examples, and the fact that the spike is confined to the top eigendirection:

![[The neural quadratic model shows the catapult on several one-dimensional examples]]

The shape of the phase in a real network, observed rather than proved — the spike in the top eigenspace of the tangent kernel, with the rest of the loss falling:

![[The catapult occurs in the top eigenspace of the tangent kernel]]

In [[Stochastic gradient descent (definition)|SGD]] the same phase appears as spikes in the training loss, each on a batch whose learning rate exceeds that batch's critical learning rate, and each dropping the spectral norm of the kernel:

![[SGD loss spikes are catapults of the batches above their critical learning rate]]

The condition the statements share is the position of the learning rate against the curvature at initialization; the band's lower edge is the critical learning rate of the following condition, and its upper edge is the maximum learning rate each source measures:

![[Learning rate above the initial stability threshold]]

![[Batch gradient above the critical learning rate]]

## Evidence and limits

- **What is proved.** The three regimes and the height of the spike are proved for the [[Neural quadratic model (definition)|neural quadratic model]] on one training example ([[The neural quadratic model shows the catapult on one training example]]) and on several one-dimensional examples ([[The neural quadratic model shows the catapult on several one-dimensional examples]]), in the wide limit $m \gg \max\{d, n\}$ with bounded inputs and labels. The multi-example theorem restricts the input dimension to one ([[One-dimensional inputs]]) and analyses the dynamics on two eigendirections of the tangent kernel; the general case is left open. Nothing is proved for a deep network itself.
- **What is observed.** That the spike occurs in the top eigenspace of the [[Neural tangent kernel (definition)|tangent kernel]] is reported empirically for five-layer fully connected and convolutional networks and Wide ResNets 10-10 on CIFAR-10, SVHN and a synthetic dataset ([[The catapult occurs in the top eigenspace of the tangent kernel]]); the source notes the top-eigenspace part is proved only for quadratic models that approximate wide networks. In [[Stochastic gradient descent (definition)|SGD]] the spikes are reported to occur exactly on the batches above their critical learning rate, with match rates of $94$–$97\%$ across three architectures ([[SGD loss spikes are catapults of the batches above their critical learning rate]]).
- **The maximum learning rate.** The sources place the upper edge differently: $4/\lambda_0$ for the solvable models ([[lewkowycz2020large]], [[zhu2024quadratic]]), about $12/\lambda_0$ for ReLU networks as a conjecture ([[lewkowycz2020large]]), and about $6\eta_{\mathrm{crit}}$ for ReLU networks in the experiments of [[zhu2024catapults]]. The exact upper edge for a deep network is not settled.
- **The link to generalization.** That more spikes mean better generalization is a correlation, not a theorem: [[A smaller batch size induces more catapults and better generalization]] reports that as the batch size decreases the number of catapults increases and the test loss falls while the alignment with the true predictor's [[Average gradient outer product (definition)|average gradient outer product]] rises, and the source offers this as its proposal for why smaller batches generalize better; the AGOP alignment helps most when the true predictor's index space is low-rank.
- **The optimizer and the loss.** The proved results are for full-batch gradient descent with the squared loss; the SGD evidence uses mini-batch SGD with the squared loss, and [[zhu2024catapults]] reports the same spikes under a cyclical learning-rate schedule ([[Learning rate schedules and warmup]]). Softmax cross-entropy and momentum are not studied in the proved results.

## Relation to other ideas

- **[[Catapult mechanism]].** The mechanism page is about how a large learning rate escapes the instability of the linearized model — the fall of the curvature under the growing error — and analyses the one-hidden-layer linear network where this is exact. This page is about the phase the mechanism produces: its band, its two edges, and the newer results that make the shape of the phase and its link to generalization precise. The two pages cross-reference; the linear network of the mechanism page is the special case of the [[Neural quadratic model (definition)|neural quadratic model]] of this page with the linear feature term zero.
- **[[Lazy training]] and [[Lazy and rich regimes]].** The catapult phase is the regime the lazy picture does not cover: above $2/\lambda_0$ the linearization breaks down even at large width, and [[zhu2024quadratic]] shows the transition from linear to catapult dynamics is not continuous in the width, since the domain of catapult dynamics can stay independent of $m$.
- **[[Edge of stability]] and [[Progressive sharpening]].** Both concern the same threshold $2/\eta$ on the curvature. At the [[Edge of stability]] the run starts below the threshold and the sharpness tends to rise towards it; in the catapult phase the run starts above $2/\lambda_0$ and the dynamics carry the curvature down through it. The [[Catapult mechanism]] page draws the same comparison of curvature measures; [[zhu2024quadratic]] names the threshold $2/\lambda_{\max}(H_{\mathcal L}(w_0))$ the critical learning rate.
- **[[Average gradient outer product]].** [[zhu2024catapults]] connects the number of catapults to generalization through the alignment of the trained predictor's [[Average gradient outer product (definition)|average gradient outer product]] with that of the true predictor: more catapults, closer alignment, better test loss.
- **[[Quadratic models of training]].** The [[Neural quadratic model (definition)|neural quadratic model]] is the object the catapult phase is proved on here; the general class of quadratic models and its relation to the linear network are on that page.
- **Open questions the sources leave.** The exact maximum learning rate of a deep network; the multi-dimensional, multi-example case of the proved dynamics beyond two eigendirections; whether the AGOP-alignment account of the generalization benefit holds in general or only in the low-rank regime; and the behaviour under softmax cross-entropy and momentum, which the proved results do not cover.