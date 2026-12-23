---
type: open-problem
summary: "Which functions of the parameters follow an equation of their own during training, exactly or up to an error that can be bounded over a long time?"
home: "[[Open problems]]"
prerequisites: ["[[Gradient flow (definition)]]", "[[Balancedness and conservation laws]]", "[[Symmetries of the loss landscape]]"]
status: open
review: draft
---

> [!open]
> For which functions of the parameters does training form an autonomous process, one whose future is determined by its present value alone, either exactly or up to an error that can be bounded over a long time?

A network with $p$ parameters is trained by a process on $\mathbb{R}^p$. A theory of training would like to follow a few numbers instead: a loss, some overlaps, a matrix of the size of the input and not of the width. This works only if the numbers know their own future. If two parameter vectors agree on the numbers and training moves the numbers differently from the two, then no equation in the numbers alone can be right. We say that training **closes** on a function of the parameters if this does not happen.

This page collects the states on which training is proved to close, the proofs that some natural states do not close, and what a symmetry contributes. It is about networks of fixed finite size.

## The question

Let $\theta_t$ be the state of training: the parameters and, if the optimizer has a memory, its buffers. Let $\psi$ map this state to $\mathbb{R}^k$, with $k$ much smaller than $p$, and let the loss be a function of $\psi(\theta)$. Without this last demand the question is empty, because a constant function closes.

- **Exact closure.** The law of $\psi(\theta_{t+s})$ given the whole past is a function of $\psi(\theta_t)$ alone. For [[gradient flow (definition)|gradient flow]] on one loss, from every start, this says that the velocity $-\partial\psi(\theta)\nabla\mathcal{L}(\theta)$ takes the same value at all parameters with the same $\psi(\theta)$.
- **Approximate closure.** There is a Markov process $\tilde z_t$ on $\mathbb{R}^k$, started at $\psi(\theta_0)$, whose expected distance from $\psi(\theta_t)$ stays below $\varepsilon$ for all $t \le T$.

> [!notation]
> - $s$ — a length of time.
> - $\tilde z_t$ — a Markov process that stands in for $\psi(\theta_t)$.
> - $\varepsilon$ — the error allowed between the two.
> - $T$ — the training time up to which the error is bounded.

An answer names the function $\psi$, its dimension $k$, the algorithm, the set of starts, and for the approximate form the error and the time. The time matters. An error bound that grows exponentially in $T$ says nothing about a long run.

Two further choices change the answer. The equation can be asked to hold for one loss, or to be the same rule for all losses of a class. And it can be asked from every start, or with an equation that depends on the start through conserved numbers. The following property makes the second choice in both: one rule for all losses, from one fixed start.

![[Intrinsic dynamic property]]

None of the papers below states a conjecture on which states close in general, so this page has none to show. What is missing for one is a class of networks and algorithms wide enough to be of interest in which the smallest closed state can be named. For two linear layers and one given loss it can now be named, by an original result of this wiki that no person has checked. For typical data it is the function together with its tangent kernel. For two layers with one output and an analytic activation that is not affine it can be named too, by another such result: it is the set of all weights that the data see. See "A lower bound" below.

## What is known

| State | Number of entries | Algorithm | Setting |
| --- | --- | --- | --- |
| Neuron covariance | $(c+d)(c+d+1)/2$ | gradient flow; full-batch gradient descent at every step size | two linear layers, every width and start |
| Function and tangent kernel | $(c+d)(c+d+1)/2-1$ | gradient flow | two linear layers, every width and start |
| All weights that the training set sees | $m(\min(n,d)+1)$ | gradient flow, gradient descent | two layers with one output and any activation; for an analytic activation that is not affine there is no smaller continuous state for typical data |
| All weights that the training set sees | $m_1\min(n,d)+\sum_{l\ge2}m_lm_{l-1}$ | gradient flow, gradient descent | fully connected networks of any depth with one output; for a typical activation there is no smaller continuous state for typical data |
| Covariance of weights and velocities | $(c+d)(2c+2d+1)$ | heavy-ball momentum in continuous time | two linear layers, every width and start |
| Sum of the units and sum of their outer products | $q + q(q+1)/2$ | minibatch SGD at every step size | models that are one quadratic form summed over units |
| Ten overlaps | $10$ | gradient flow | linear recurrent network of rank one |
| Weights modulo the rotations of hidden layers and one shift for each wide one | at least $(2r+1)\min_lm_l$ with $r=\min(n,d,c)$ | gradient flow | linear networks with three or more layers, typical data and starts |
| End-to-end matrix | $cd$ | gradient flow | two linear layers, special starts only |
| Path lifting | one for each path | gradient flow, near the start | ReLU networks, no zero parameter |

> [!notation]
> - $c$ — the output dimension.
> - $q$ — the number of trainable parameters of one unit.

### States that close from every start

For two linear layers the state that closes is a matrix of the size of the input and the output together. It holds what the network computes, and also how large the input and output weights are along each direction.

![[Gradient flow on two linear layers closes on the neuron covariance at every width]]

[[Gradient descent on two linear layers closes on the neuron covariance at every step size|Gradient descent closes on the same matrix]], at every step size and after every number of steps. The equations hold for as long as training runs, and they have been used over an unbounded time: [[Gradient flow on two linear layers converges exponentially from every start with a positive support gap]], and [[Gradient descent on two linear layers converges at a linear rate from every start with a positive support gap|the same for gradient descent]] below an explicit step size. With momentum, velocities have to be added to the state ([[zhang2026global]], Section 5).

The same happens for any model that is a sum over units of one quadratic form in the weights of the unit, now with stochastic gradients.

![[Minibatch SGD on a neural quadratic form closes on two moments of its units]]

A recurrent example is [[Gradient flow on a rank-one linear recurrent network closes on ten overlaps]]. It shows what the extra entries are for. Four overlaps fix the function that the network computes. The other six are invisible to the loss, and two networks that differ only in them can learn differently.

### The function that the network computes is mostly not a closed state

The end-to-end matrix is a smaller state than the covariance. It closes from special starts.

![[Gradient flow from a relaxed balanced start closes on the product of two linear layers]]

With one input and one output, every start is special in this sense.

![[The scalar product of two weight vectors has a closed gradient flow from every initialization]]

In general, a random start is not.

![[A random start of two wide linear layers almost surely does not close on their product]]

For widths up to the larger of the two dimensions, a start that is not relaxed balanced fails a [[Without relaxed balance two linear layers lack the strong intrinsic dynamic property for their product|stronger form of the property]], which also tests losses that are smooth only by pieces. For larger widths the starts that close are [[Which starts of two wide linear layers close on their product|known completely]] if both factors have full row rank. These negative results are about exact closure for all losses at once. They do not show that the end-to-end matrix fails to close for one given loss, and they do not say by how much it fails.

For ReLU networks, [[A ReLU network closes on its path lifting near a start with no zero parameter|gradient flow closes on the path lifting]] near almost every start, for as long as no weight passes through zero and no unit switches on or off for a training input. That state removes the rescaling symmetry, and it is not small.

### What a symmetry gives, and what it does not

A symmetry of the training process always gives a closed state: the orbit.

![[The orbit of a Markov process with a symmetric transition law is a Markov process]]

The symmetry can come from two places.

**From the architecture.** Rotate or reflect the hidden layer of a two-layer linear network, that is, multiply its stacked weights from the right by an orthogonal matrix. The loss does not change, and a gradient step from the rotated weights is the rotated gradient step. Two weight configurations are related in this way exactly if they have the same [[neuron covariance of a two-layer linear network|neuron covariance]]. So the covariance names the orbit, and the argument of the theorem gives its closure again.

**From the data.** Let the inputs have a law that does not change under rotations, and let the labels depend on the input through a few fixed directions. A step on a fresh sample then has the same law after a rotation that keeps these directions. The orbit of the input weights is given by their inner products with each other and with the directions, whose number does not grow with the input dimension. These are the order parameters of [[Online learning dynamics in teacher-student models]]. With independent, identically distributed input coordinates and no preferred coordinate the symmetry is under permutations of the coordinates, and the closed state is [[The empirical measure of an exchangeable Markov chain is a Markov chain|their empirical distribution]].

What a symmetry does not give:

- **A small state.** The state has the dimension of the parameter space less that of an orbit. Permutations are a finite group, and the empirical distribution that they leave has as many degrees of freedom as the weights.
- **Closure from the symmetry of the loss alone.** The update has to commute with the group. The loss of two linear layers is unchanged under all invertible changes of the hidden basis, and the invariant of this larger group is the end-to-end matrix. A gradient step commutes with the rotations among them only. So the covariance closes from every start, and the end-to-end matrix only from special ones.
- **A closed state from the conserved quantities.** Conserved quantities restrict where training can go. Two starts with the same end-to-end matrix and the same conserved spectrum can still move the end-to-end matrix differently ([[zhang2026global]], Remark E.3). For [[Feed-forward blocks with GELU or SiLU units have no conservation law|GELU and SiLU blocks]] there is no conservation law that holds for all data, so there is nothing of this kind to start from.
- **Anything for a law that is nearly symmetric.** The theorem needs an exact symmetry, and its source has no approximate version. One case with an error bound is under "Approximate closure" below.

## What a solution would have to show

**Approximate closure under an approximate symmetry.** The exact results need a law of the inputs that is exactly symmetric, or a layer that is exactly quadratic. If the transition law differs from a symmetric one by a small amount in a stated distance, how far does the orbit of the state move from the closed process by time $T$? A solution would bound the error in terms of that amount and of $T$, and would say when it stays bounded for all time, for example because the closed process contracts towards a minimum. A bound that holds for a fixed number of steps only, or that needs the error rate times $T$ to be small, answers a part. The one bound of this sort in the papers here is for a quadratic form that is replaced by one with fewer units, whose state has a lower rank. It assumes Lipschitz updates and grows exponentially with the number of steps ([[ziyin2026neural]], Corollary 3).

Original work of this wiki has a bound for the overlaps of one-pass SGD. [[Online SGD on sign-symmetric inputs with dependent coordinates keeps its overlaps near the solution of a closed equation]] replaces the symmetry under rotations by the much smaller one under flips of the signs of the input coordinates, together with [[Sign-symmetric inputs whose squared coordinates have contrasts of bounded variance|a condition that keeps large groups of squared coordinates from varying against the others]]. For weights that are spread over the coordinates the error is of the order $d^{-1/2}$ over a number of steps in proportion to $d$, and a power of $1/d$ up to a small multiple of $d\log d$ steps. The amount by which the symmetry fails shows as the sum over the coordinates of the fourth power of their weights. The bound grows exponentially with the time, so the question for long times is open there too. An [[On inputs with dependent coordinates the overlaps of online SGD deviate from their closed equation by the order of the inverse root of the dimension|experiment]] measures the rate and shows that a start on two coordinates does not follow the equation.

**The error of the end-to-end matrix.** Exact closure for all losses has probability zero for a random start of two wide linear layers. The author of that theorem leaves approximate closure open ([[tao2026when]], Section 8). A solution would measure the distance between the true path of the end-to-end matrix and that of its best closed equation, as a function of the width and of the scale of the start.

**How far a small random start is from the closed equation.** At small weights a smooth layer is a quadratic form up to an error of third order ([[A layer with permutable units is a quadratic form in them at small weights]]), and quadratic forms close. But training makes the weights grow. The source gives no bound on the error along the run. It reports that the approximation fails for large initial weights ([[ziyin2026neural]], Limitations). In runs from very small weights with a random teacher, for a perceptron and for an attention layer, network and form agree for about the first 100 of 2,000 steps (its Appendix C, Figure 6). A solution would follow the error from a start with small weights until the loss has fallen, and say how it depends on the size of the starting weights.

**The smallest closed state of an adaptive optimizer.** The closed states above need the update to be a combination of past gradients and past weights with coefficients that the state itself determines. Adam divides each coordinate of the gradient by a running size of that coordinate. Rotations of the hidden units do not commute with this division; permutations do. So the arguments above leave for Adam a closed state on the empirical distribution of the units and their buffers, which is not small. Whether a small one exists, exactly or with a bounded error, is not known from the papers here, and their experiments with Adam do not test it. [[ziyin2026neural]] trains a small network and its quadratic form with Adam from the same small weights and finds the same curves (Section 7 and Appendix C). This compares the two models. It does not say whether two moments of the units determine either of them. [[ger2026learning]] finds that under Adam the weights of a nonlinear recurrent network do not stay Gaussian, and that its equations for the ten overlaps, which are derived for gradient flow and Gaussian weights, then fail (Appendix B.4.1).

**A lower bound.** To call a state the smallest, one has to show that no function of fewer numbers closes. For the end-to-end matrix the argument compares dimensions: the losses together move the covariance over a set of more dimensions than the matrix has entries. For a single loss and gradient flow or gradient descent there are now bounds, which are original work of this wiki that no person has checked. A state that determines the loss exactly and depends continuously on the parameters has at least as many numbers as the Hessian has distinct nonzero eigenvalues at any critical point. For a smooth network that can fit its $n$ examples this is typically at least $n$ ([[An exact prediction of the loss curve needs one number for each distinct curvature at a critical point]]). So a small state can only be right up to an error, in a limit, or for special starts and data. With an error the count changes. In the lazy regime a number of values that grows like the logarithm of the training time times the logarithm of the accuracy is enough to predict the rest of the loss curve, and no continuous summary does with fewer in the worst case ([[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]]). For two linear layers the count is exact: [[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel]]. For almost every training set gradient flow needs one number less than the neuron covariance has, and gradient descent with a finite step needs them all, at every width of at least $c+d$. So the known closed state is as small as it can be, up to one number.

Two affine layers are the exception among networks with an analytic activation. With three linear layers or more there is again no exact state of a fixed size: by [[The smallest exact state of a linear network with three or more layers grows with its width]] it has at least three times as many numbers as the narrowest hidden layer has units. [[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]]: for almost every training set an exact state of a network with one output that is continuous has at least as many numbers as there are weights that the training set sees, at every width. So for such a network a small exact state exists only for exceptional data, such as a law with a symmetry, or for special starts. For typical data and starts what is left is approximate closure. The same holds at every depth for a [[Typical activation|typical activation]], one that is not specially chosen, and the curve then contains even more: by [[For a typical activation the loss curve determines the network, its weights and its training set]] two runs whose exact loss curves agree for a short time have the same depth, the same widths, and the same weights and training set, up to the order of units and examples and rotations of the inputs and outputs. A ReLU network has a smaller exact state as long as no unit changes the examples on which it is active: [[wang2026dynamical]] derives five moments for each pattern for one input with a bias. No lower bounds are known here for networks that learn features up to an error, or for stochastic or adaptive training. An upper bound is: [[At every width the path of training with a bounded analytic activation stays near a subspace of few dimensions]]. For two layers in the mean-field scaling with a bounded analytic activation, a number of values of the order of the logarithm of the accuracy predicts the loss up to a fixed time with a fixed error, and this number does not grow with the width. So for such networks and almost every training set an exact continuous prediction needs all weights that the data see, and an approximate one does not. The values can be the losses at a few later times. They can also be the loss and its first derivatives in the time at the start, which one can compute without training, but the bound on their number then grows exponentially with the time. Whether a number that is polynomial in the time is enough at the start is open.

How much one exact loss curve can contain is shown by [[The loss curve of a run into a generic minimum determines the whole loss landscape]]: if the loss is real-analytic and the run ends in a nondegenerate minimum whose curvatures satisfy no relation with integer coefficients, then the curve fixes the number of weights and the loss at all weights, up to a rotation and a shift. It is an original result of this wiki that no person has checked.

A negative answer would also settle a part: a network and a data distribution for which every state on which training closes up to a fixed error has a dimension that grows with the width.

## Approaches tried

**The geometry of the gradients.** [[marcotte2026intrinsic]] asks when the matrix that turns gradients into velocities is a function of the state. It gives two tests on the kernels of differentials: an inclusion that is necessary for a stronger form of the property (its Theorem 2.14), and a condition that holds exactly if the state and the conservation laws determine the parameters near the start (its Theorem 2.17). This gives exact results for ReLU networks near a start and for linear networks of any depth with square weight matrices and a relaxed balanced start (its Theorem 3.11). [[tao2026when]] adds that, under regularity conditions, closure from one start for all losses is equivalent to the matrix being a function of the state and of conserved quantities (its Theorem 4.2). Both are about gradient flow and exact closure. The second is a preprint by one author, who used AI tools and writes that the checks made "do not constitute verification by human experts" (its Section 8).

**A larger state that closes.** [[zhang2026global]] does not ask the end-to-end matrix to close and follows the covariance instead. This gives convergence for all time from starts that need not be balanced. The paper says that for ReLU units homogeneity does not give the same closure (its Appendix D.4).

**Expansion at small weights.** [[ziyin2026neural]] replaces a layer by its quadratic form and solves the closed equations of the form. The step from the form back to the network is made in experiments.

**Low-rank recurrent networks.** [[ger2026learning]] uses the ten overlaps to predict differences between networks that compute the same function. For a nonlinear activation the closure needs many neurons and weights that stay Gaussian, which training does not guarantee.

**Limits of high dimension.** Another way is to give up exact closure at fixed size and let the dimension grow with the number of steps in proportion to it. [[wang2017scaling]] does this for online regression: [[Weights and target of high-dimensional online regression follow a deterministic law]]. A limit of this kind covers a number of steps in proportion to the dimension, and it gives no error bound for a run that is much longer.
