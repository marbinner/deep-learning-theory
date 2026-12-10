---
type: concept
summary: "The trajectory of gradient flow from a small initialization, which stays near a critical point, leaves it, and stays near the next, so that the loss falls in plateaus."
home: "[[Training dynamics]]"
prerequisites: ["[[Learning dynamics of deep linear networks]]", "[[Critical points and saddle points]]"]
frameworks: []
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A network trained from a small initialization does not move smoothly to a solution: its trajectory stays near one critical point of the loss, leaves it, and stays near the next, so that the training loss falls in plateaus. In a diagonal linear network this holds for the whole trajectory, and in a deep linear network it is proved for the first jump and conjectured for the rest.

**Saddle-to-saddle dynamics** is the shape of a gradient flow trajectory in a network whose output is a product of its parameters, when the parameters start small. The trajectory is a sequence of long stays near critical points joined by fast transitions, and each critical point it visits is a partial fit of the data: a matrix of low rank in a deep linear network, a vector with few nonzero coordinates in a diagonal one. It matters for two reasons. It accounts for the staircase that the training loss of a small-initialization run shows, and it says which solution training reaches: a sparse or low-rank one, selected by the parametrization and the vanishing initialization rather than by a penalty term. It is the counterpart, at the other end of the range of initialization scales, of the lazy regime, in which the network stays close to its linearization and the loss falls without plateaus ([[jacot2022saddle]]).

## Intuition

The origin of the parameter space is where a small initialization puts the network. In a network of depth at least two it is a critical point, and it is a saddle rather than a minimum whenever the zero function is not a solution. There the loss is flat to first order: the network has to move before it can fit anything, and the smaller the initialization the longer it takes. [[Initialization scale decides whether a deep linear network starts near a minimum or a saddle]] says how the two distances behave. When the variance of the parameters is a negative power of the width with an exponent above one, the distance from the initialization to the nearest saddle shrinks as the width grows while the distance to the nearest global minimum stays of order one, so a wide network with a small initialization starts next to a saddle and far from a solution ([[jacot2022saddle]], Section 3).

At depth above two the saddle at the origin is highly degenerate, and the source reports that the first-order derivatives of the loss vanish there, so it is not the kind of critical point that [[Strict saddle|strict saddle]] arguments handle; the source analyses the paths that leave it directly ([[jacot2022saddle]], Section 5).

The escape from the origin is not arbitrary. [[Gradient flow escapes the origin of a deep linear network along a rank-one path]] says that the first part of the trajectory is, up to a rotation of the hidden layers, the trajectory of a network of width one. The fastest way out of the origin is to switch on a single direction, the one given by the largest singular value of the gradient of the cost at the origin, and the path that follows it grows at the fastest rate any path out of the saddle can ([[jacot2022saddle]], Section 5.1). The network therefore behaves as a smaller network while it climbs out.

That path ends at a critical point of a width-one network, which may be a local minimum among width-one networks. Its inclusion in the wider network is a saddle, provided that it is not already a global minimum and that the network is wide enough; the source notes that for a network at least as wide as the smaller of the input and the output every critical point that is not a global minimum is a saddle ([[jacot2022saddle]], Section 5.2). The source expects the network to escape this saddle along an optimal escape path, the inclusion of a width-two path, and the pattern to repeat with one more unit each time ([[jacot2022saddle]], Section 5.2). Under that expectation the training loss is a staircase, with one plateau per visited saddle.

## The smallest model that shows it

The model in which the whole trajectory is understood is the [[Diagonal linear network (definition)|diagonal linear network]]. Its prediction is a linear function whose coefficients are products of two parameters, one from each layer, so the loss is convex in the coefficients and not convex in the parameters; the origin of the parameters is a saddle whose value is the loss of the zero predictor ([[pesme2023saddle]], Section 2.1).

The critical points of this loss have a simple form, and it is what makes the plateaus interpretable.

![[The saddles of a diagonal linear network are sparse constrained minimizers]]

Each saddle is therefore a partial fit: the network has set some coefficients to nonzero values that fit the data as well as possible with those coefficients alone, and the rest to zero ([[pesme2023saddle]], Section 2.1). The trajectory moves from one partial fit to another.

The source works through a two-dimensional instance with two samples, in which the loss has, besides the target, three critical points: the origin, a point on the first axis and a point on the second ([[pesme2023saddle]], Section 3.1). Gradient flow from a small initialization jumps from the origin to the first, from the first to the second, and from the second to the target, and the first coordinate is switched off again on the way. The example shows that the active set need not grow: a coordinate can deactivate when the fit of the others makes its contribution unnecessary.

What forces a jump is a balance that the dynamics has to keep. In the limit of a vanishing initialization the trajectory is described by a mirror flow on the convex loss, and the accumulated gradient of the loss along the trajectory is constrained to lie in a fixed interval in every coordinate; a coordinate of the prediction can be nonzero only when its accumulated gradient sits at an end of the interval ([[pesme2023saddle]], Section 3). The process stays at a point while the constraint holds and has to jump at the first time a coordinate reaches an end. The next point is the minimizer of the loss subject to the signs that the accumulated gradient has fixed, which is exactly the constrained fit above. The construction is close to the LARS algorithm for the Lasso path, though each step depends on the whole trajectory rather than on the current point alone ([[pesme2023saddle]], Section 3.2).

## Formal statement

For the diagonal linear network the description is a theorem, and it covers the whole trajectory.

![[Saddle-to-saddle dynamics in a diagonal linear network]]

The theorem is a complete description rather than an existence statement: it also gives the recursion that produces the visited values and the times, so the plateaus are the stretches during which the process sits at one of its values, and the drops are the jumps ([[pesme2023saddle]], Theorem 2).

Two further results say what the visited points are in the simple case. When the design matrix satisfies a restricted isometry property and the coordinates of the target are separated, the process takes one step per nonzero coordinate of the target, in decreasing order of magnitude, and the $k$-th jump time lies between $1/(|\beta^\star_k| + 5\varepsilon \lVert \beta^\star \rVert)$ and $1/(|\beta^\star_k| - 5\varepsilon \lVert \beta^\star \rVert)$ ([[pesme2023saddle]], Proposition 2).

![[A diagonal linear network activates the coordinates of a sparse target in decreasing order of magnitude]]

In that case the process learns the support of the target one coordinate at a time, and the time of each jump is close to the reciprocal of the magnitude of the coordinate it adds, so the largest coordinate is learned first and the loss falls to zero at the last jump ([[pesme2023saddle]], Proposition 2).

For a deep linear network of any depth the proof covers the first jump, from the origin to a rank-one saddle ([[jacot2022saddle]], Section 5.1).

![[Gradient flow escapes the origin of a deep linear network along a rank-one path]]

The first jump is therefore a rank-one event: the network leaves the origin along a single direction and behaves as a network of width one until it reaches the critical point of that width-one path ([[jacot2022saddle]], Section 5.2).

Beyond that first jump the deep linear network result is a conjecture, and it is the statement that gives the phenomenon its name.

![[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]]

The conjecture adds that the same thing happens at every rank: each visited critical point is, up to a rotation, the inclusion of a local minimum of a network of the width it has reached, and the widths increase until the last critical point, which is a global minimum or a point at infinity ([[jacot2022saddle]], Conjecture 3).

Which of these behaviours a run shows is decided by the scale of the initialization, and the same paper separates the three regimes ([[jacot2022saddle]], Section 6).

![[Initialization scale decides whether a deep linear network starts near a minimum or a saddle]]

The three cases are the three regimes: the kernel regime below one, the mean-field regime at one, and the saddle-to-saddle regime above one ([[jacot2022saddle]], Section 6).

## Evidence and limits

Both theorems are about gradient flow, the limit of gradient descent as the step size goes to zero, and neither gives a rate in the initialization scale: the diagonal-network theorem says that the trajectory converges to a piecewise-constant process, and the deep-network theorem that it converges to a width-one gradient flow path, but neither says how fast ([[pesme2023saddle]], Section 4; [[jacot2022saddle]], Section 5.1). The experiments that support the deep linear network conjecture use gradient descent with a small step and a small initialization, while the theorem is about gradient flow ([[jacot2022saddle]], Section 5.3).

The deep linear network conjecture is supported by the source's numerical experiments rather than by a proof, and the paper says what a proof of the later jumps would need ([[jacot2022saddle]], Section 5.3 and Section 5.5). That leaves the description of the whole trajectory, beyond the first jump, as a statement about what the source expects and not about what it has shown.

The two models are linear in their input, so neither covers feature learning in a nonlinear network: the diagonal network chooses which coordinates to use, and the deep linear network computes a matrix. The deep linear network paper reports that similar plateaus can be observed in nonlinear networks and suggests that the regimes it describes could be generalized to them, which is a suggestion and not a result ([[jacot2022saddle]], Section 7).

Where the initializations are large the phenomenon disappears, and that is part of the content rather than a failure of it. In the kernel regime the source reports that the parameters converge to a nearby global minimum without approaching a saddle, that the loss decreases exponentially when the cost is strictly convex, and that there is no low-rank bias; it observes a tradeoff between that fast convergence without low-rank bias and a low-rank solution at the cost of an asymptotically infinite training time ([[jacot2022saddle]], Section 6).

For the diagonal network the limits are those of the model. The analysis makes no assumption on the data beyond general position, and it covers the under- and the overparametrized settings, but it is a statement about the squared loss and about a network whose two layers are diagonal ([[pesme2023saddle]], Section 5). The source says that deeper diagonal architectures do not change the result, and that it expects the same limit for other convex losses, with one step of its proof, the uniform boundedness of the iterates, left to be adapted ([[pesme2023saddle]], Section 4).

## Relation to other ideas

The staircase is related to the ordering of learned modes in a deep linear network, though the source claims a generalization rather than an identity. The exact solutions of [[learning dynamics of deep linear networks]] learn the singular modes of the data one after another, each at a speed set by its singular value, from an initialization chosen to align with those modes. The saddle-to-saddle source describes that line of work as finding a similar plateau effect in a very specific setting and with a very carefully chosen initialization, and presents its own result as a generalization of it ([[jacot2022saddle]], Section 1.2).

The visited critical points are not arbitrary points of the landscape: they are balanced, in the sense that the weight matrices of consecutive layers satisfy a symmetry relation, because balancedness is preserved by gradient flow and the origin is balanced ([[jacot2022saddle]], Remark 4). [[Balancedness and conservation laws]] is the general account of that invariant.

The end point of the trajectory is a solution selected by the parametrization and the vanishing initialization rather than by a penalty. In the diagonal network it is the minimum $\ell_1$-norm solution of the regression problem, the sparse vector that the parametrization selects among the solutions that fit ([[pesme2023saddle]], Section 2.2), and the source compares its recursion with the LARS algorithm that computes the Lasso path ([[pesme2023saddle]], Section 3.2). That is an [[implicit bias]] of the parametrization rather than of a penalty term, and the low-rank form of the same question is the subject of [[Matrix factorization]]. The same source describes incremental learning, the observation that a network learns simple structure before complex structure, and the saddle-to-saddle process as two facets of the same idea ([[pesme2023saddle]], Section 5), which is how the [[simplicity-to-complexity learning order]] and this page are related.

What is open is the second jump and every jump after it in a deep linear network, and the whole picture in a nonlinear one. The conjecture states what a proof of the later jumps would need, and the source suggests that the regimes and dynamics it describes could be generalized to nonlinear networks because similar plateaus can be observed there ([[jacot2022saddle]], Section 5.5 and Section 7).
