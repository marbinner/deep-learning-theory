---
type: concept
summary: "The geometry of the training objective as a function of the weights."
aliases: [Loss surface]
home: "[[Optimization]]"
prerequisites: []
frameworks: []
models: ["[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> The training objective is a non-convex function of millions of weights, but the low-loss region it defines is not a collection of isolated valleys: in the image classifiers where it has been measured, the minima that training reaches are joined by curved paths along which the loss stays low. This is proved for all sublevel sets of deep linear networks and for the zero-loss manifold of wide two-layer ReLU teacher-student networks, and for one hidden layer the barrier between points of a sublevel set vanishes as the width grows; a ReLU network with two hidden units can have low-risk parameters that no such path joins.

**The loss landscape** is the shape of the training objective $\mathcal{L} : \mathbb{R}^p \to \mathbb{R}$ as a function of the $p$ parameters $\theta$ of the network: where its minima are, how they are connected, and how high the loss rises between them. It is the object that gradient-based training actually navigates, and its study begins from a tension. The objective is non-convex, the number of local optima and saddle points can grow exponentially in the number of parameters, and the loss is high along a line segment connecting two optima ([[garipov2018loss]], Section 1). These observations suggest that the local optima are isolated, and that training that starts from a random initialization is trapped in the valley it falls into. What the last eight years have found is that the optima are not isolated: [[draxler2018essentially]] conjecture that the low-loss region is one connected component, and [[garipov2018loss]] and [[draxler2018essentially]] join independently trained networks by curves along which the loss stays near its endpoint value. This page draws the picture as part theorem, part measurement, and says which is which.

Two questions organize the subject, and [[freeman2016topology]] poses them in this order: the **topology** of the level sets $\Omega_\tau = \{\theta : \mathcal{L}(\theta) \le \tau\}$ — are they connected at each level $\tau$ — and, given that they are, their **geometry**: how much the loss can rise on a path inside them, and how long such a path has to be.

> [!notation]
> - $\tau$ — the threshold: the level of the loss below which the region is considered.

The first question decides whether bad local minima exist at all: if every level set is connected, every local minimum is global. The second decides how much uphill climbing a path between two minima must pay, and how hard it is to find.

## Intuition

A loss landscape is read through three objects, each with its own note.

A **[[connecting curve between two parameter vectors|connecting curve]]** is a continuous path $\gamma : [0,1] \to \mathbb{R}^p$ from one parameter vector to another. The straight line segment $\gamma(s) = (1-s)\theta_1 + s\theta_2$ is the first candidate, and it is the one the older picture assumes: two optima separated by a barrier that the segment must cross. A **[[minimum energy path]]** is the best candidate of all, the path that minimizes the largest loss on the path; its largest loss is the barrier between the two endpoints. A **[[Error barrier|error barrier]]** measures what a segment costs: the largest error along it, above the mean error of its endpoints.

The empirical finding is that the segment is the wrong object and a curved path is the right one: between two independently trained networks the loss rises high along the straight line, but a one-bend polygonal chain or a Bezier curve between the same two networks keeps it near the endpoints' value ([[garipov2018loss]], Section 4). The minimum energy path computation of [[draxler2018essentially]] finds the same thing from the other side: the lowest barrier between two minima of a deep residual or dense network is close to the loss at the minima themselves, and [[garipov2018loss]] read the lower barriers of the residual networks as their loss surfaces being more regular than those of the classical models.

Why the landscape should be like this, the sources offer two explanations, both qualitative and both about spare capacity ([[draxler2018essentially]], Section 5). **Resilience**: in a network with dozens or hundreds of units per layer, a change in one parameter can be absorbed by the others adjusting, so a single parameter can be moved without raising the loss much. **Redundancy**: a network has more units than its task needs, and the extra units choreograph a transition — the source's example exchanges two hidden units of an XOR network through a third that stands in for one of them, at no loss cost. Both say that the low-loss region is wide and connected because the network is overparameterized; neither is a theorem, and [[garipov2018loss]] reports that widening the fully connected layers of its network shrinks the barrier.

## The smallest model that shows it

The smallest setting in which the topology can be computed exactly is a linear network, where the answer is provable and the proof is short. Take a [[deep linear network (definition)]] of depth $L$, the map $f(x;\theta) = W^{(L)} \cdots W^{(1)} x$, with the squared loss and no penalty on the parameters. The loss is a polynomial of degree $2L$ in the entries of the $W^{(l)}$, so it is not convex, but its level sets are: for every level $\tau$, the set $\Omega_\tau$ is connected, and every local minimum is global. The proof is an induction over the depth that collapses two adjacent layers into one product, which does not increase the loss ([[freeman2016topology]], Proposition 2.2 and its proof in Appendix B.2). The connectivity survives a ridge penalty $\lambda > 0$ when the depth is two, and the width condition is that every hidden layer is strictly wider than the smaller of the input and the output.

The same paper shows that one hidden non-linear layer is enough to destroy this: on data from a mixture of two Gaussians, a single-hidden-layer ReLU network with **two hidden units** has two parameter vectors of arbitrarily small risk — one that bisects the two components, one that swaps the bisectrices — such that every path between them passes through a first-layer matrix of rank one, where the risk is at least $1/2$ ([[freeman2016topology]], Section 2.3.1). The construction extends to any half-rectified architecture when the data distribution is designed adversarially. Non-linearity plus a data distribution that the network can fit exactly, then, is what makes the landscape hard; and the remedy the paper proves is width: with $m$ hidden units the risk gap along a connecting path vanishes as $m^{-1/d}$, so a wide one-hidden-layer ReLU network is asymptotically connected at every energy level.

## Formal statement

The proved part of the subject begins with [[freeman2016topology]]'s theorem for a one-hidden-layer ReLU network, on the oracle risk, with the level-set topology as its stepping stone. The proposition below is the bridge from topology to minima.

![[A single-hidden-layer ReLU network is asymptotically connected]]

The theorem gives a path whose risk exceeds the endpoints' by an explicit gap; its corollary says the gap vanishes as the width grows, at the rate $O(m^{-1/d})$ for input dimension $d$. What it does not say is as important: the path is constructed in the proof, the risk is the population risk rather than the empirical one, and the regularizer is a norm constraint on the first layer with an $\ell_1$ penalty on the readout. The source itself lists the extension to the multilayer case and the move from oracle to empirical risk as open ([[freeman2016topology]], Section 5).

For one hidden layer with first-layer weights in the Euclidean unit ball and an $\ell_1$ penalty on the readout, under the standing hypotheses of Assumption 3.1 (inputs of finite second moment; for almost every label a loss convex and globally Lipschitz in the logit, with finite expected absolute value at logit zero; and a finite uniform lower bound on the expected risk), on the expected risk and for every fixed level above $e_\infty$, the sublevel thickening decays as $m^{-1/(d-1)}$ for input dimension $d\ge2$ and every sufficiently large width, and is zero for $d=1$ for every width at least four. For a wide two-layer ReLU student with width at least twice the teacher width minus one, a unit readout and no biases, fitting a teacher with orthonormal weights with inputs uniform on the unit sphere in $\mathbb{R}^d$ under squared loss, any two global minima of the population risk are joined inside the zero-loss manifold.

![[With one hidden layer the barrier between points of a sublevel set decays with the width]]

![[Any two global minima of a wide two-layer ReLU teacher-student network are joined inside the zero-loss manifold]]

The observed part is the mode connectivity of the deep networks. [[garipov2018loss]] and [[draxler2018essentially]] found it independently in 2018, by two procedures that fix the endpoints and optimize the path between them: a parametric curve whose average loss is minimized over its bend, and a minimum energy path relaxed under the component of the gradient perpendicular to the path. Their findings are empirical results, and this page states them as such.

The conjecture that ties them together is [[draxler2018essentially]]'s: the low-loss region of a trained network is one connected component.

![[The low-loss region of a trained network is one connected component]]

## Evidence and limits

The evidence is of three kinds, and the three do not weigh the same.

**Proved.** The level sets of a deep linear network are connected (no penalty, any depth with the width condition; ridge penalty, two layers); a one-hidden-layer ReLU network with the $\ell_1$-penalized readout of [[Single-hidden-layer ReLU network with a sparse readout]] is asymptotically connected, with the gap $O(m^{-1/d})$; for a one-hidden-layer ReLU network with a bounded first layer and an $\ell_1$-penalized readout, under inputs of finite second moment and a convex loss globally Lipschitz in the logit, with finite expected absolute value at zero and a uniform lower bound on the expected risk, the barrier above a sublevel set decays with width and vanishes in one input dimension; and the zero-loss manifold of a wide two-layer ReLU teacher-student network with orthonormal teacher weights on the unit sphere is connected. All except the deep-linear level-set result, which covers both the empirical and population risks, are results about the population risk of a fixed architecture, not about the training loss on a finite sample. In the other direction, the two-hidden-unit counterexample shows that no connectivity theorem can hold for all data distributions and all half-rectified architectures, and the source builds the mixture data set that makes the point numerically (Appendix E.1 of [[freeman2016topology]]).

**Observed.** The curve-finding of [[garipov2018loss]] connects independently trained VGG-16, ResNet-158, Wide ResNet-28-10, ResNet-164 and fully connected and recurrent networks on CIFAR-10, CIFAR-100, MNIST and PTB, with the training loss and test error near their endpoint values along the curves; the straight segment between the same endpoints reaches up to 90% test error. The minimum energy paths of [[draxler2018essentially]] connect ten minima per architecture of basic CNNs, ResNets-20 to -56 and DenseNets on CIFAR-10 and CIFAR-100, with barriers that shrink as the networks get deeper and wider; for ResNet-32 on CIFAR-10 the largest training loss on a path is 0.0097 against 0.0057 at the minima. Both procedures are heuristics: a path that is found is an upper bound on the true barrier, and a failure to find one certifies nothing. [[freeman2016topology]] make the same point about their own path-search algorithm: it certifies a connection when it converges, but a failure to converge is "highly suggestive of a true disconnection" and not a proof (Appendix E.1).

**Conjectured.** That the low-loss region is one connected component, [[The low-loss region of a trained network is one connected component]], is supported by the observations above and proved for no network trained in practice. The authors of [[draxler2018essentially]] say why: a formal proof is complicated by the loss depending on the architecture and on the training set, and real data does not lend itself to a compact mathematical representation (Section 5).

The limits of the whole subject are these. Every positive statement about a trained network is an empirical finding on a particular architecture, data set and training procedure; the proved theorems concern the population risk of shallow, linear and realizable teacher-student networks, with the deep-linear level-set result also covering the empirical risk; and the geometry that is measured is the geometry of the training loss on a finite sample, which [[freeman2016topology]] note is not what their theorem bounds. [[draxler2018essentially]] read their paths as evidence that minima are points on one connected manifold (Abstract and Section 1). [[garipov2018loss]] report that the curves are not unique (Section 4) and that the test error along some curves is higher at some points than at their endpoints (Table 2).

## Relation to other ideas

The loss landscape is the parent of the whole hub. [[Critical points and saddle points]] concerns the points where the gradient vanishes and whether gradient methods escape them; [[Spurious local minima]] concerns the local minima that are not global, which connected level sets rule out; [[Spin-glass models of loss landscapes]] replaces the network by a random function to count its critical points, the approach [[freeman2016topology]] set out to avoid by working with the real network. [[Hessian spectrum]] and [[Sharpness]] measure the local geometry — the curvature at a point — where this page is about the global geometry — how points are joined. [[Symmetries of the loss landscape]] describes the degenerate directions that every network has, from permuting hidden units to rescaling layers, and they are why a "minimum" is never a single point.

The two pages that study the connectivity finding in detail are siblings of this one: [[Mode connectivity]] for the curves between independently trained networks, and [[Linear mode connectivity]] for the straight line between networks trained from one initialization with different SGD noise, which [[frankle2020linear]] report holds after an early step of training for the vision networks they study, with LeNet already stable at initialization. [[Jamming transition in neural networks]] reads the point where a network first fits all of its data as a constraint-satisfaction transition, which is where the low-loss region begins. What is open is stated by the conjecture above: no proof exists that the low-loss region of a deep network trained in practice is connected, and the explanations offered — resilience and redundancy — are qualitative.