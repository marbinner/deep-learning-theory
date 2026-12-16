---
type: concept
summary: "How many object manifolds a linear readout can separate, as a measure of the geometry of a representation."
home: "[[Feature learning]]"
prerequisites: ["[[Critical storage capacity]]", "[[Margin (definition)]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> The manifold capacity of a linear readout is the largest number of object manifolds per neural dimension that it can separate with a given margin, and in high dimension it is set by two numbers read off the statistics of the anchor points of the maximum-margin solution: the anchor radius and the anchor dimension of the manifold shape.

**Manifold capacity** is the answer to a question a perceptron readout of a sensory representation must face: how many objects can one linear layer tell apart when each object is not a point but a set — the manifold of responses to all its variants — and the sets must all land on the correct side of the hyperplane? [[chung2016linear]] computed the capacity for balls and line segments; [[chung2018classification]] extends it to arbitrary compact geometry by a replica calculation (Section I of [[chung2018classification]]). Beyond understanding fundamental limits for classification capacity, the geometric measures the theory produces offer quantitative tools for assessing how perceptual manifolds are reformatted in brain and artificial systems (Section I of [[chung2018classification]]). It sits with the [[Critical storage capacity|critical storage capacity]] of a perceptron on points, of which it is the generalisation: the point capacity is the manifold capacity of zero-dimensional manifolds, and the manifold theory sandwiches the manifold capacity between the point capacity and the point capacity shifted by the manifold dimension.

## Intuition

A perceptron classifies points by a hyperplane: each point must lie on the correct side, at least a margin $\kappa$ away. An [[Object manifold|object manifold]] is a continuum of points — every response to every variant of one object — and the readout must classify every point of every manifold. A manifold is harder than a point (the article's own decomposition of the two effects the source develops). First, it has extent: the point of the manifold closest to the hyperplane sets the margin, so a large manifold eats into the margin and the readout can separate fewer of them. Second, its directions cost: in the limit of large manifolds the hyperplane must lie orthogonal to the manifold's basis directions, and each such direction is a dimension of the space the readout cannot use for the other manifolds (Section II of [[chung2018classification]]).

> [!notation]
> - $\kappa$ — the margin required of every training pattern in the constraints; the source writes it `\kappa`.
> - $D$ — the affine dimension of one manifold, as in [[Object manifold]]; the shape set of the manifold is the set of its $D+1$ affine coordinates in [[chung2018classification]].
> - $D_{\mathrm{g}}$ — the manifold Gaussian dimension of the shape, as in [[Manifold Gaussian dimension (definition)]].
> - $P$ — the number of manifolds in the ensemble, as in [[Object manifold]].
> - $N$ — the dimension of the neural state space, as in [[Object manifold]].
> - $\alpha$ — the load: the number of manifolds per neural dimension, $\alpha = P/N$, as in [[Random manifold directions and random balanced labels]]; the capacity of $D$-dimensional balls of radius $R$ at margin $\kappa$ is written $\alpha_D$ in [[The capacity of high-dimensional balls equals the point capacity at an effective margin]].

The two effects trade off against each other, and the theory of [[chung2018classification]] shows the trade-off is governed by two statistics of the maximum-margin solution. For a random Gaussian field induced on the manifold's basis directions, the solution selects one point of the manifold's convex hull — the **anchor point** — and the anchor points, over the ensemble of fields, have a mean squared length, the [[Manifold anchor radius (definition)|anchor radius]] $R_{\mathrm{M}}$, and an angular spread, the [[Manifold anchor dimension (definition)|anchor dimension]] $D_{\mathrm{M}}$. A manifold that is small in the directions the readout feels, and high-dimensional ($D_{\mathrm{M}} \gg 1$), has a small anchor radius and is classified like a point at an effective margin; a manifold that fills its subspace has a large anchor radius and drives the capacity to $1/D$. The cross-over between the two regimes is at $R_{\mathrm{g}} \propto 1/\sqrt{D_{\mathrm{g}}}$, the [[Manifold Gaussian radius (definition)|Gaussian radius]] and [[Manifold Gaussian dimension (definition)|Gaussian dimension]] of the shape, and in the scaling regime the effective margin is $R_{\mathrm{g}} \sqrt{D_{\mathrm{g}}}$ — half the Gaussian mean width of the shape.

## The smallest model that shows it

The smallest manifold that is not a point is a line segment: the responses to one physical parameter, such as contrast, sweep a segment in the neural state space. [[chung2016linear]] compute its capacity exactly at zero margin: for $P$ segments of relative extent $R$ in $\mathbb{R}^N$, the load at which a perceptron separates them is

$$\alpha_{1}^{-1}(0, R) = \frac{1}{2} + \frac{2}{\pi} \arctan R ,$$

falling from $\alpha_1 = 2$ — the capacity for points, at $R = 0$ — to $\alpha_1 = 1$ at $R = 1$ and to $\frac{2}{3}$ for unbounded lines ($R \to \infty$). Each term has a reading (the writer's): the $\frac{1}{2}$ is the point capacity, the $\frac{2}{\pi}\arctan R$ the cost of the segment's extent. At $R = 1$ there are no statistical correlations between the endpoints of a segment and the problem becomes equivalent to classifying $2P$ random points with average norm $\sqrt{2N}$, so $\alpha_1(\kappa, 1) = \frac{1}{2}\alpha_0(\kappa/\sqrt{2})$ ([[chung2016linear]]); at $R \to \infty$ the readout must be orthogonal to every segment direction, and the problem reduces to classifying the centers in the $N - P$-dimensional null space of the directions, which costs one more unit of inverse capacity. The general bound of [[chung2018classification]] — the capacity lies between the point capacity and the point capacity plus $D$ — is attained at both ends of this example: at $R = 0$ the segment is a point and $\alpha_1^{-1}(0, 0) = \frac{1}{2}$, and as $R \to \infty$ the readout is orthogonal to every segment direction and $\alpha_1^{-1}(0, \infty) = \frac{3}{2} = \frac{1}{2} + 1$.

## Formal statement

The capacity is a definition, and its value for random manifolds is a result of the replica calculation. The definition:

![[Manifold capacity (definition)]]

The bounds that hold under the assumptions of [[Random manifold directions and random balanced labels]], without the replica calculation:

![[The manifold capacity is bounded by the point capacity plus the manifold dimension]]

The replica calculation, exact in the thermodynamic limit:

![[The replica capacity of object manifolds is the Gaussian average of the anchor cost]]

The high-dimensional approximation, which reduces the geometry to the two anchor numbers:

![[A high-dimensional object manifold is classified like a ball of its anchor radius and dimension]]

Two special shapes, where the geometry is worked out in closed form:

![[The Gaussian dimension of a high-dimensional ellipsoid-one ball is twice the log of its dimension]]

![[The capacity of high-dimensional balls equals the point capacity at an effective margin]]

And the effect of imbalanced labels, where below a scaled sparsity of one the capacity depends on the sparsity and the size only through the scaled sparsity:

![[Sparse labels raise the manifold capacity only below a scaled sparsity of one]]

## Evidence and limits

The evidence is the agreement of the theory with numerical maximum-margin simulations throughout [[chung2018classification]]: the capacity of $\ell_2$ ellipsoids, $\ell_1$ balls and ring manifolds matches the mean-field estimates and the ball approximations (Sections V and VI of the source), and the theory was checked on real data by fitting an ellipsoid to the SVD spectrum of the readout-layer representation of one ImageNet class in a GoogLeNet, where the Gaussian dimension of the fitted ellipsoid is of order fifteen against a nominal dimension of $1023$ (Section V.1, Fig. 8 of the source). [[chung2016linear]] checks its line-segment capacity against simulations at modest dimension, $N = 200$, and finds agreement (Fig. 1 of the source); its ball capacities are checked against simulations at $D = 50$ and $D = 20$ (Fig. 2 of the source).

The limits are those of the model. The calculation is replica-symmetric and in the thermodynamic limit $N, P \to \infty$ with the load fixed; the manifolds are idealized — compact subsets of affine subspaces, classified through their convex hulls, with randomly oriented basis vectors and random labels ([[Random manifold directions and random balanced labels]]) — and the theory is about the separability of fully observed manifolds, not about training a classifier on a finite sample. Correlations between the affine subspaces of different manifolds are excluded, and the source lists them, together with generalization from finite samples and unrealizable classification, as extensions left to future work (Section VII of [[chung2018classification]]). The replica calculation is replica-symmetric: the source proves the capacity of Eq. (11) within that approximation (Appendix A of [[chung2018classification]]), and does not analyse the stability of the replica-symmetric saddle point.

## Relation to other ideas

The manifold capacity generalises the [[Critical storage capacity|critical storage capacity]] of a perceptron on points: the point capacity is the manifold capacity of zero-dimensional manifolds, and the bounds of the manifold theory sandwich the manifold capacity at zero margin between the point capacity $\frac{1}{2}$ and the point capacity shifted by the manifold dimension, $\frac{1}{2} + D$. It is the capacity of the [[Perceptron readout of object manifolds]], the linear decoder of a sensory representation, and it measures the geometry of that representation by what the decoder can do: the [[Manifold anchor radius (definition)|anchor radius]] and [[Manifold anchor dimension (definition)|anchor dimension]] are the two numbers that, together, determine the capacity of a high-dimensional manifold, and they are the manifold-geometry measures the source proposes for assessing how perceptual manifolds are reformatted in brain and artificial systems. The effective margin $R_{\mathrm{g}} \sqrt{D_{\mathrm{g}}}$ of the scaling regime is half the Gaussian mean width of the shape, and the source relates this margin to the Gaussian mean width of convex bodies (Section IV.6 of [[chung2018classification]], citing its reference [24]). The source studies the sparse-manifold case against the known effect of sparse labels on the capacity of random points (Section VI.2 of [[chung2018classification]], citing [12]).