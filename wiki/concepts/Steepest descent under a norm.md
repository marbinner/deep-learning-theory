---
type: concept
summary: "Steepest descent in a norm takes the step of smallest norm with the largest first-order decrease; the norm fixes the direction of every step, and sign descent and Shampoo without accumulation are its infinity- and spectral-norm members."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Sign descent (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A gradient step is the Euclidean member of a family that has one member for every norm: steepest descent in a norm takes the step of smallest norm that decreases the loss the most, the norm fixes the direction of every step, and sign descent and Shampoo without accumulation are its members for the infinity and the spectral norms.

**Steepest descent under a norm** chooses each step as the update of smallest norm that gives the largest first-order decrease of the loss. The norm and the sharpness are chosen before training and the Hessian is never computed, so the method is first-order; what the choice of norm fixes is the geometry in which "smallest" is measured. The Euclidean norm gives [[Gradient descent (definition)|gradient descent]], the $\ell_1$ norm gives coordinate descent, the $\ell_\infty$ norm gives [[Sign descent (definition)|sign descent]], and the spectral norm gives the update that [[Shampoo]] makes when the accumulators of its preconditioners are switched off ([[gunasekar2018characterizing]], Section 2.4; [[bernstein2024old]], Propositions 2 and 5). The norm matters twice: it sets the direction of every step, and on separable data with the exponential loss, when the maximum-margin separator of the unit ball is unique, it sets the direction in which the iterates diverge ([[gunasekar2018characterizing]], Theorem 6).

The page is about the identity that makes the family, not about which norm a network should use. The sources prove what a step is and where steepest descent goes. Which norm trains a network better is a question for experiments, and the page has one: on GPT-2 the spectral norm gives a lower validation loss than the Frobenius norm, but steps that belong to no such norm do nearly as well as the spectral one ([[shumaylov2026muon]]).

## Intuition

At parameters $w$ with gradient $g$, steepest descent minimizes the local quadratic model

$$g^\top \Delta w + \frac{\kappa}{2} \lVert \Delta w \rVert^2$$

over the update $\Delta w$, where $\kappa$ is the sharpness and $\lVert \cdot \rVert$ is the chosen norm. The first term asks for a large first-order decrease; the second charges for the size of the step, measured in that norm. The minimizer lies on the sphere of radius $\lVert g \rVert_\star / \kappa$, where $\lVert \cdot \rVert_\star$ is the dual norm, at the point where the sphere first touches a level set of the linear function. The shape of the ball therefore decides the direction of the step, and the gradient enters only through the point of the ball that it selects.

> [!notation]
> - $g$ — the gradient of the training objective at the current parameters.

The four norms that the sources work out have balls of different shapes, and each shape gives a different update:

- The Euclidean ball is round, so the touching point is opposite the gradient: every coordinate moves in proportion to its gradient, and the step length is the Euclidean norm of the gradient.
- The $\ell_\infty$ ball is a cube, so the touching point is a vertex: every coordinate moves by the same amount, in the direction of the sign of its gradient, and the step length is the $\ell_1$ norm of the gradient.
- The $\ell_1$ ball is a cross-polytope, so the touching point is a vertex on a coordinate axis: only the coordinate of the largest gradient moves, which is coordinate descent.
- The unit ball of the spectral norm is the set of matrices whose largest singular value is at most one, and the touching point is the product of the two orthogonal factors of the singular value decomposition of the gradient: every singular value of the step is the same, and the step length is the sum of the singular values of the gradient.

The sharpness only scales the step: it divides every update by the same number, and the choice of direction is the norm's. The length of the step is the dual norm of the gradient, so the norm sets the scale as well as the direction, and the sharpness sets the overall size once the norm is chosen. For a given gradient, the norm therefore decides both the direction and the scale of the step.

## The smallest model that shows it

The smallest example is a two-parameter problem with the gradient $g = (1, 2)$ and sharpness $\kappa = 1$, where the three classical norms give three different updates. Each is the closed form of the update, with the dual norm of the gradient as the step length:

- The Euclidean norm gives $\Delta w = -(1, 2)$: the step length is $\lVert g \rVert_2 = \sqrt{5}$ and the direction is opposite the gradient.
- The $\ell_\infty$ norm gives $\Delta w = -3 \, (1, 1) = (-3, -3)$: the step length is $\lVert g \rVert_1 = 3$ and the direction is the sign vector.
- The $\ell_1$ norm gives $\Delta w = -2 \, (0, 1) = (0, -2)$: the step length is $\lVert g \rVert_\infty = 2$ and the direction is the coordinate of the larger entry.

The three updates point in three directions, and the coordinates that move are different: all of them under the Euclidean norm, all of them by the same amount under the infinity norm, and only one under the $\ell_1$ norm. The example says what the norm does to the direction, and not which update is better: the three solve three different problems, because the penalty is measured in a different norm in each.

## Formal statement

The object of the page is the update rule, which the wiki states once and every result below assumes.

![[Steepest descent in a norm]]

The source separates the update into a step size and a direction: the norm fixes the direction and, through its dual norm, the step size, and the sharpness only scales the length.

![[Steepest descent separates its step size from its direction]]

The infinity norm is the member that the source works out first, and its update is the direction of sign descent.

![[Sign descent is steepest descent under the infinity norm]]

The $\ell_1$ norm is the third classical member: its update is coordinate descent, which the source names as the case of the $\ell_1$ norm (Section 2.4 of [[gunasekar2018characterizing]]).

The spectral norm is the member for a weight matrix. Its update is the semi-orthogonal matrix of the gradient, and the Shampoo step with its accumulators switched off is the same matrix.

![[Shampoo without accumulation is steepest descent under the spectral norm]]

Not every step along the singular directions of the gradient belongs to the family. A norm of a matrix that does not change under rotations gives a step with the singular vectors of the gradient and with weights in the same order as its singular values. Equal weights, as in the spectral norm, are the extreme case.

![[Steepest descent in a unitarily invariant norm keeps the order of the gradient's singular values]]

The norms above are examples rather than a complete list. The anthology generalizes them to a modular norm, which gives each layer a scale and a norm of its own and one step size for the whole network, and gives the steepest descent update for it (Proposition 7 of [[bernstein2024old]]). It argues from this that layers of the same shape may deserve different norms, because a linear layer and an embedding layer play different roles in the network ([[bernstein2024old]], Section "Epilogue").

The norm also decides where training goes. On separable data with the exponential loss, steepest descent in a norm converges in direction to the maximum-margin separator of the unit ball of that norm, when that separator is unique, for every initialization and every bounded step size below an explicit bound.

![[Steepest descent in a norm converges to the maximum-margin separator of its ball]]

The same holds on a network that is homogeneous in its parameters, with infinitesimal steps and in a weaker form: once the training loss is small enough, every limit point of the normalized parameters is the direction of a point that satisfies the first-order conditions of the maximum-margin problem in the norm of the method ([[Limit directions of normalized steepest descent flow on homogeneous networks are KKT points of the margin problem in its norm]]).

## Evidence and limits

The identities are about one step, given a gradient. [[bernstein2024old]] proves them for the optimizers with their exponential moving averages switched off, and for Shampoo with its accumulators switched off, and proves no convergence theorem for any of them. It says that the precise role of the exponential moving average is perhaps still open, and its evidence that the choice of norm matters in training is not an experiment of its own: it cites work that reports learning-rate transfer across scale when layers are equipped with better norms, and it separately notes that Shampoo's win of the external tuning track of the 2024 AlgoPerf competition is why Shampoo is garnering interest as a fast training method ([[bernstein2024old]], Prologue and Epilogue).

Both results on this page about where a training run ends are for losses with no finite minimizer. The first is for a linear predictor. [[gunasekar2018characterizing]] proves it for separable data and the exponential loss, and says that it extends to losses with tight exponential tails, including the logistic and sigmoid losses, along the lines of earlier work (Section 3). Its step-size bound is needed: coordinate descent with exact line search can take infinite steps and converge in a direction that is not the maximum-$\ell_1$-margin one (Theorem 6 and the paragraph after it).

For a loss with a unique finite root, such as the squared loss, a general norm does not by itself fix the solution; a quadratic norm does. The same source gives a least-squares problem with two examples in three dimensions, on which steepest descent in the $\ell_{4/3}$ norm converges to a global minimum that depends on the step size, and on which even the limit of infinitesimal step size is not the interpolator closest to the initialization in that norm (Example 5 and Section 2.4). What survives there is the case of a quadratic norm, which coincides with [[Mirror descent]] under a quadratic potential (Section 2.4).

The update itself need not be unique. When the unit ball has a face on which the linear function $g^\top z$ is constant, several points of the ball attain the largest inner product, and the source says that any minimizer is a valid steepest descent update (Section 2.4 of [[gunasekar2018characterizing]]). The $\ell_1$ norm is the case that matters: when several coordinates tie for the largest gradient, coordinate descent may take any convex combination of them.

Whether the norm matters for how fast a network trains is less clear. The anthology argues that the choice of norm should be made deliberately and by the role of the tensor, and calls turning that choice into a science beyond its scope; it reports no experiment of its own that measures one norm against another ([[bernstein2024old]], Prologue and Epilogue). One paper varies the step around that of [[Muon]] and measures the final loss of a language model:

![[Random or inverted singular values in place of Muon's equal ones give nearly the same validation loss on GPT-2]]

Raising the singular values to powers between Muon's and gradient descent's corresponds to a family of norms, the Schatten norms, and the validation loss changes gradually along it. But it stays nearly as low on the other side of Muon, where the weights are inverted, and with pseudo-random weights, and there no norm that rotations leave unchanged makes the step the steepest one. So on this task the good loss is not explained by steepest descent in such a norm. The experiment is on one model and one kind of data, it reports no seeds for the sweep, and it does not test whether the runs end at the same solution. The paper also proves that random weights do not prevent convergence: with the full gradient of one matrix, the smallest gradient so far tends to zero ([[Spectral descent with random singular values reaches a stationary point at a rate of one over the number of steps]]).

The page therefore says what step each norm makes. Which norm is better is known here for one task only.

## Relation to other ideas

[[Gradient descent (definition)|Gradient descent]] is the Euclidean member: with the Euclidean norm the direction is opposite the gradient and the step length is the Euclidean norm of the gradient, which is the update of the first result on the page. The $\ell_1$ member is coordinate descent, and the $\ell_\infty$ member is [[Sign descent (definition)|sign descent]], the rule that moves every coordinate by the same amount.

[[Adam]] is close to the infinity member without being it. With its two exponential moving averages switched off, Adam's update is the sign of the gradient, which is the direction of steepest descent in the $\ell_\infty$ norm ([[bernstein2024old]], Equations 6 and 7). With the averages on, Adam multiplies that sign by a per-coordinate factor that estimates the relative variance of the gradient, so the step is no longer the plain sign of the gradient; the page [[Adaptive gradient methods]] treats that family.

Shampoo is the spectral member with its accumulators switched off, and [[Muon]] makes the same semi-orthogonal matrix of its momentum rather than of the gradient: it replaces the momentum by the product of the two orthogonal factors of its singular value decomposition and steps along the result ([[Muon]]). The matrix that Muon steps along is the matrix that [[Shampoo without accumulation is steepest descent under the spectral norm]] gives as the direction of steepest descent under the spectral norm, with the momentum in place of the gradient.

For a quadratic norm, steepest descent is [[Mirror descent]] with a quadratic potential, and it then reaches the interpolator closest to the initialization in that norm; the source shows that this does not hold for a general norm, whose steepest descent limit depends on the step size ([[gunasekar2018characterizing]], Section 2.4). The source contrasts steepest descent with methods motivated by convex or approximate second-order theory, and argues that the three optimizers it studies are first-order instead ([[bernstein2024old]], Prologue).

The implicit bias of the algorithm is where the choice of norm is most visible: on separable data with the exponential loss, and when the maximum-margin separator of the unit ball of the norm is unique, the direction of the iterates is that separator, so the classifier that training selects is the solution of a different maximum-margin problem for each norm ([[gunasekar2018characterizing]], Theorem 6; [[Optimizer-dependent implicit bias]]). The page [[Learning-rate-free methods]] is the other half of the design problem: once the norm is fixed, the step size still has to be chosen, and the source argues that Prodigy without its exponential moving averages is sign descent whose step size, under two approximations, grows until the weights escape the linearization of the loss at the initialization ([[bernstein2024old]], Story III).

The theorems on [[Muon]] and [[Adam]] with their momentum are on the page [[Optimizer-dependent implicit bias]]. They show that with a vanishing learning rate, a run that converges in direction comes close to steepest descent, for Muon in the spectral norm and for Adam in the $\ell_\infty$ norm ([[gronich2026implicit]]).

What the sources leave open is the choice itself: which norm belongs to which layer, and whether the choice can be made from the role of the tensor rather than by experiment. The anthology states that ambition and does not carry it out ([[bernstein2024old]], Epilogue).
