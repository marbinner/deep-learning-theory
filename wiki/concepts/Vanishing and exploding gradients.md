---
type: concept
summary: "Gradients shrink or blow up exponentially with depth unless the network is conditioned to prevent it."
home: "[[Optimization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The gradient a deep network back-propagates is a product of one factor per layer, so it shrinks or grows exponentially with depth unless the network is conditioned — by its initialization, its recurrence or its architecture — to keep that product from doing so.

**Vanishing and exploding gradients** is the name for the two failure modes of back-propagation in a deep network. The gradient of the loss with respect to an early layer is transported backwards through every layer between that layer and the output, and each layer contributes one factor: a weight matrix times the diagonal matrix of the activation's derivative. A product of many such factors is exponentially sensitive to their typical size. If the factors are on average larger than one the gradient explodes; if they are on average smaller than one it vanishes. In either case the early layers receive gradients whose scale grows or shrinks exponentially with the depth, which [[pennington2017resurrecting]] associate with slow learning. The source shows, at the critical initialization of a deep linear network (Section 2.4), that depth sets the spread of the spectrum: orthogonal weights keep every singular value at one, while Gaussian ones spread them out, the largest growing linearly with the depth. Vanishing and exploding gradients were an early obstacle to training deep networks, which normalized initialization and normalization layers largely removed ([[he2016deep]]).

## Intuition

Think of the network as a chain. A change at the output is passed backwards along the chain, and at every link the chain either stretches or shrinks the signal by a fixed factor on average. A signal stretched by a fixed factor above one at each of many links grows exponentially; a factor below one shrinks it exponentially. The gradient is the signal passed backwards, so it inherits whatever the chain does to it.

Two things set the factor at each link. The weight matrix of the layer scales the signal, and the activation's derivative scales it again, because the derivative of a saturating activation is small away from the origin and the derivative of a rectified activation is zero on one side. A network whose layers each multiply the signal by something near one on average is *critical*: the signal neither grows nor decays on the way back. A network whose layers multiply by something other than one is *ordered* (the signal decays, vanishing gradients) or *chaotic* (the signal grows, exploding gradients).

The mean size of one factor is not the whole story, though. Even when the average factor is exactly one, the individual factors spread out: a few directions of the input are stretched and many are shrunk, and the spread grows with depth. A network can be critical on average and still be badly conditioned, with a handful of directions whose gradients are far larger or smaller than the rest. The strongest condition, *dynamical isometry*, asks that every factor be close to an isometry, so that no direction is stretched or shrunk at all.

## The smallest model that shows it

The smallest model that shows the mechanism is a single layer applied repeatedly, and the cleanest example is a linear network, where each factor is just a weight matrix. Take a deep linear network whose layers are random matrices. If the entries are drawn independently from a Gaussian scaled to keep a typical vector's norm, the product of the layers has singular values that spread out with depth: a few become large and many become small, even though the mean squared singular value stays one. [[saxe2013exact]] report that for this initialization the learning time grows with depth on MNIST, which they attribute to the anisotropy of the spectrum, and that an orthogonal initialization gives depth-independent learning times (Section 3, Figure 6A).

![[A deep linear network with orthogonal critical initialization has an orthogonal input-output Jacobian]]

Replace the Gaussian matrices with random orthogonal ones and the product is again orthogonal: every singular value is one, at every depth, and the gradient is perfectly conditioned. This is the smallest model that separates the two initializations, and it is the observation [[pennington2017resurrecting]] build on (their Introduction).

The same mechanism appears in a recurrent network, where the chain is the recurrence rather than the depth. The gradient that a step $\tau$ contributes to a parameter at an earlier step $k$ carries the product of the one-step Jacobians between them, each a diagonal matrix of activation derivatives times the recurrent weight matrix, as the two statements below write it.

![[A recurrent network's gradient decays exponentially when its recurrent weights contract]]

![[An orthogonal recurrent weight matrix keeps the back-propagated gradient from growing]]

The first says that if the recurrent weights contract, the product decays and the long-term gradient vanishes; the second says that if the recurrent weights are orthogonal, the product is bounded by the activation derivatives alone and does not grow. Between them they show both failure modes and the orthogonal fix in the recurrent setting, which is the smallest model of the phenomenon.

## Formal statement

The phenomenon is a property of the product structure of back-propagation, and the statements below make it precise in the three settings the wiki has: the input-output Jacobian of a deep network, its singular value distribution at critical initialization, and the recurrent gradient.

The object every statement is about is the [[Input-output Jacobian]], the derivative of the network's output with respect to its input, which is the product of one diagonal matrix of activation derivatives times one weight matrix per layer.

![[Input-output Jacobian]]

At critical initialization the mean squared singular value of this Jacobian is $\chi^L$, where $\chi$ is the mean squared singular value of one layer's factor: exponential in the depth unless $\chi = 1$. The two statements below say what happens to the whole spectrum at and around that critical line, for the two random-matrix ensembles the source computes.

![[A deep linear network with orthogonal critical initialization has an orthogonal input-output Jacobian]]

![[A Gaussian initialization leaves the input-output Jacobian of a deep ReLU network ill-conditioned at depth]]

The linear statement is the base case: orthogonal weights give a perfectly conditioned Jacobian at every depth, while Gaussian weights give one whose largest singular value grows linearly with the depth. The ReLU statement says that no Gaussian initialization, even a critical one, keeps the Jacobian well-conditioned, because a fraction of the units is always in the nonlinear regime and the spread of the singular values grows with the depth. Orthogonal weights do not rescue ReLU: the source proves that the same linear growth of the largest singular value holds for critical orthogonal ReLU networks as well (Section 2.5.2), so the ReLU nonlinearity is what destroys the isometry the linear networks have. The sigmoidal network is where orthogonal weights do rescue the conditioning — the source proves that the largest singular value can stay $O(1)$ in depth for orthogonal hard-tanh networks while it grows linearly for Gaussian ones (Section 2.5.2) — and the experiment below measures the learning-speed consequence for orthogonal tanh networks.

![[On CIFAR-10 the most isometric of three critically initialized networks learns orders of magnitude faster]]

## Evidence and limits

The evidence is of three kinds, and they do not carry the same weight.

The product structure and the linear-network statements are theorems about random matrices at large width: [[pennington2017resurrecting]] computes the singular value distribution of the input-output Jacobian in the limit of infinite width by free probability, and checks it against simulations of width $1000$. They say what the Jacobian looks like at initialization, not what training does with it. The fixed-point approximation on the pre-activation variance is the source's own, and it is good for large depth when the signal-propagation recursion reaches its fixed point in a few layers.

The recurrent statements are theorems about a bound on the gradient's norm, not about training: a gradient that vanishes can still be nonzero, and neither source claims its condition is necessary for learning a long dependency. The orthogonal-recurrent bound bounds the gradient with respect to a hidden state, transported through the recurrence, by the product of the norms of the diagonal matrices of activation derivatives.

The learning-speed evidence is an experiment. [[pennington2017resurrecting]] train depth-$200$, width-$400$ networks on CIFAR-10 at critical initialization and find that the most isometric network learns orders of magnitude faster than the least isometric one, with the ordering robust across optimizers. This is a correlation between dynamical isometry at initialization and learning speed on these networks and this dataset, not a theorem that isometry causes faster learning in general. The $O(\sqrt{L})$ learning time and $O(1/L)$ optimal learning rate are measured for orthogonal tanh networks by SGD, and the source describes the collapse onto a single curve as intriguing rather than derived.

What the page does not claim: that vanishing or exploding gradients is the only reason a deep network is hard to train. [[he2016deep]] report that with normalized initialization and intermediate normalization layers in place, the degradation problem that remains is not caused by vanishing gradients — the backward gradients have healthy norms — and conjecture exponentially low convergence rates instead. Vanishing and exploding gradients is one obstruction to trainability, addressed by conditioning the layers; it is not the whole of it.

## Relation to other ideas

Two architectural answers to the training difficulty that vanishing and exploding gradients are one part of are residual connections and normalization layers ([[he2016deep]]).

[[Residual connections]] are the architectural answer: a skip path lets the added layers approximate identity mappings, which [[he2016deep]] find removes the degradation problem that remains once normalization layers are in place.

[[Normalization layers]] are the other architectural answer: [[he2016deep]] credit them, with normalized initialization, with enabling networks with tens of layers to start converging.

The conditioning view connects to the spectrum of the layers. The linear-network measurement [[A random orthogonal initialization gives learning times that do not grow with depth]] is the experiment [[pennington2017resurrecting]] build on (their Introduction, citing [[saxe2013exact]]), where the singular values of the input-output Jacobian are the object whose spread the two Jacobian statements above bound.