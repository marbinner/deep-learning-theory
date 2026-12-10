---
type: concept
summary: "Random functions from statistical physics, used to count the critical points of a loss and to rank them by their value and their index."
home: "[[Optimization]]"
prerequisites: ["[[Loss landscape]]", "[[Critical point]]"]
frameworks: ["[[Statistical mechanics of learning]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Replace the loss of a network by a random homogeneous polynomial on a sphere and its critical points become countable: their mean number grows exponentially in the dimension, their values lie in a band above the ground state, and inside that band they are ordered in layers by their index. Under independence, redundancy and uniformity, the loss of a fully connected rectifier network takes this form.

**Spin-glass models of loss landscapes** are the family of random functions that statistical physics has studied for decades, put in place of a network's loss so that the landscape can be analysed exactly. The move is a substitution: the loss of a network is a fixed, highly structured function of millions of weights, and the Hamiltonian of a spherical spin glass is a random homogeneous polynomial of a chosen degree on a sphere of chosen dimension. What the substitution buys is a complete answer to two questions that the network's landscape does not answer — how many critical points there are, and what their values are — and what it costs is that the answer is about the random function and not about the network. The bridge between the two is an approximation, stated as three assumptions by [[choromanska2015loss]], and it is the only reason the model says anything about deep learning.

The two questions are the ones [[Loss landscape]] poses for the real thing. **Counting** asks how many critical points lie below a level, and the answer is exponential in the dimension with a rate that is known in closed form. **Ranking** asks which of them are minima, which are saddles, and how their values are ordered; the answer is that the critical values of an index that does not grow with the dimension lie in a band whose ends are the ground state and a threshold energy, and that inside the band they are ordered in layers, the lowest ones being local minima. Both answers are statements about the mean number of critical points and about probabilities, and neither is a statement about a typical landscape.

## Intuition

The object at the centre is a random function on a sphere. Fix a dimension $\Lambda$ and an order $D$, and draw every coefficient of a homogeneous polynomial of degree $D$ independently from a standard normal distribution; restrict the polynomial to the sphere of radius $\sqrt{\Lambda}$. That is the [[Spherical spin-glass Hamiltonian]]: its order is the depth of the network that the model stands for, and its dimension is the $D$-th root of the product of the sizes of that network's $D+1$ layers. Because the coefficients are independent and Gaussian, the function has no structure at all beyond its degree: there is no data in it, no architecture, no target, and no optimizer. Every property of its landscape is a property of a random polynomial.

Three facts make such a function tractable. First, it is a Gaussian process, so the joint distribution of its values at finitely many points is a multivariate normal, and the conditional distribution of its Hessian at a critical point of a given value is a Gaussian random matrix with a shift. Second, the Kac–Rice formula turns the count of critical points into an integral over the sphere of a determinant of that Hessian, and the integral becomes an expectation over the eigenvalues of a matrix of the Gaussian orthogonal ensemble. Third, the eigenvalues of that ensemble obey a large-deviation principle, so the count has an exponential rate that can be written down. The whole of [[auffinger2013random]] is these three steps, and the upshot is a formula.

The picture that comes out is the one the word *landscape* promises, with the valleys counted rather than visited. Far below the ground state there is nothing: no critical point has a value smaller than the global minimum, up to a correction that vanishes per spin. Above it lies a band in which every critical value of an index that does not grow with the dimension is found, and the top of that band is a threshold energy: above it, every critical point has an index that grows with the dimension, so a critical point that is nearly flat in all directions cannot be high up. Inside the band the values are layered: up to the first layer every critical value is a local minimum, the layer above it holds local minima and saddles with one direction down, the next adds saddles with two, and so on. A local minimum can therefore sit in any of the layers up to the threshold, and to reach another minimum from the lowest one a path has to climb above the first layer, because the barrier is bounded below by the difference between the two layers.

This is the opposite of the older intuition that a non-convex landscape is a field of isolated valleys behind high walls. In the model the lowest minima are close to one another in value and there are enormously many of them, and what is hard is not finding a minimum but finding the *lowest* one: the barrier to cross grows with the dimension, and [[choromanska2015loss]] argues from it that reaching the global minimum takes a time that grows exponentially. The same paper reads the picture as the explanation of why training a large network works and why the global minimum of the training loss is not worth finding.

## The smallest model that shows it

Take the order to be two. Then the Hamiltonian is a quadratic form, and the model is exactly a random symmetric matrix on a sphere. Let $M$ be a $\Lambda\times\Lambda$ matrix whose entries above the diagonal are independent centred Gaussians of variance $1/(2\Lambda)$ and whose diagonal entries are independent centred Gaussians of variance $1/\Lambda$, a matrix of the Gaussian orthogonal ensemble. The Hamiltonian of order two is

$$\mathcal{L}_{\Lambda,2}(w)=(Mw,w),$$

and its critical points on the sphere are the eigenvectors of $M$: the gradient of the quadratic form restricted to the sphere vanishes exactly where $Mw$ is parallel to $w$, which is the eigenvector equation. There are $2\Lambda$ of them, and their critical values are the eigenvalues of $M$ ([[auffinger2013random]], Remark 2.3).

> [!notation]
> - $M$ — a matrix of the Gaussian orthogonal ensemble: a symmetric matrix with independent centred Gaussian entries of variance $1/(2\Lambda)$ above the diagonal and $1/\Lambda$ on it.

Everything the general theory says can be read off this case. The number of critical points is $2\Lambda$, linear in the dimension and not exponential, because the order is two and the model is trivial in this respect ([[auffinger2013random]], Remark 2.11). The critical values are the eigenvalues of a random matrix, so they fill the interval of the semicircle, and the lowest of them converges to the bottom of that interval: the ground state per spin of the order-two model. To see which of the critical points are minima, note that at an eigenvector of $M$ the Hessian of the quadratic form restricted to the sphere has eigenvalue differences along the other eigendirections, so the number of directions that go down is the number of eigenvalues below the one at the point: the eigenvectors of the smallest eigenvalue are the minima, those of the next eigenvalue have index one, and so on up. The layers of the general theory do not appear here in the same form, because there are only $\Lambda$ distinct critical values for $2\Lambda$ critical points, but the order they prescribe is the order of the eigenvalues: the smallest gives the minima, the next the saddles of index one, and so on up.

The case shows what the two parameters do. The dimension $\Lambda$ is the number of spins and it sets the number of critical points and the width of the band of values; the order $D$ sets the *shape* of the landscape, and it is the order that makes the count exponential. For $D=2$ the model is a random matrix and the landscape is a sphere with $2\Lambda$ points on it; for $D\ge3$ the count of critical points grows as $\exp(\Lambda\mathcal{G})$ with a positive rate, and the layered structure appears.

## Formal statement

Two results give the count, and two give the rank.

The count is the complexity: the exponential rate of the mean number of critical points below a level, and of those of a fixed index. [[auffinger2013random]] computes both in closed form, and the formula is the answer to the first question the model was built for. The rate is positive above the ground state, so the mean number of critical points is exponentially large in the band below the threshold; the rate of a fixed positive index is strictly smaller than the rate of the local minima, so the minima dominate the saddles by an exponential factor, and the probability that a critical point recovered in the band is a saddle rather than a minimum tends to zero.

![[The mean number of critical points of the spherical spin glass grows at an explicit exponential rate]]

The rank is the band and the layers. The band says that a critical value of an index that does not grow with the dimension cannot lie above the threshold energy, and the ground state bounds it from below; the layers say that a critical value of index at least $k$ cannot lie below the level at which the expected number of such critical values vanishes, so the lowest values are minima, then minima and one-direction saddles, and so on.

![[Critical values of bounded index of the spherical spin glass lie in a band]]

![[The lowest critical values of the spherical spin glass are ordered in layers by index]]

Both are statements about probabilities of finding *any* critical value in a region, and both follow from the count by Markov's inequality. They are not statements about how many critical points a typical landscape has at a given level: that would need a control of the second moment of the count, which [[auffinger2013random]] says it does not have (Remark 2.16). What the model delivers, then, is a bound on where critical values can be, not a census of them.

The step to a network is the third result. Under the paper's three assumptions — that the variables attached to the paths are independent, that the parameterization is redundant, and that it is uniform — together with a spherical constraint on the weights and a binary task with two opposite labels, the loss of a fully connected rectifier network is a random homogeneous polynomial of degree equal to its depth, which is the Hamiltonian. The order of the spin glass is the depth of the network, and its dimension is the number of distinct weights the network keeps.

![[The loss of a fully decoupled rectifier network is the Hamiltonian of a spherical spin glass]]

## Evidence and limits

The evidence for the model is exact and the evidence for the bridge is not, and the difference is the whole of the subject.

**Proved, for the random function.** The complexity formula, the band, the layers and the ground-state bound are theorems of [[auffinger2013random]], proved from the Kac–Rice formula and the large-deviation principle for the spectrum of the Gaussian orthogonal ensemble. Nothing in them is approximate, and nothing in them is about a network.

**Approximate, for the network.** The passage from the network to the Hamiltonian rests on the assumptions of [[choromanska2015loss]], and the paper is explicit that it is an approximation: it drops the dependencies between the variables of different paths, replaces the network by a reduction image with few distinct weights, spreads those weights uniformly over the graph, and confines them to a sphere. Two theorems bound how much the replacement changes the predictions, but the equivalence of the losses is stated and deferred to a supplementary material. The paper also says that no description of the optimization problem exists for a network with its real dependencies, so the decoupling is a change of model and not a step towards a theorem about networks.

**Observed, for the networks.** [[choromanska2015loss]] runs the experiment twice, once on the Hamiltonian and once on networks, and reports that the two behave alike: the losses at the solutions concentrate as the size grows, and in the networks the correlation between training and test loss falls with the width. What is compared is the shape of a distribution across a thousand runs, not a number, and the losses of different widths are put on one axis by a power law that is fitted and not derived.

![[Losses at the solutions of a wider network concentrate and decorrelate from the training loss]]

The limits are these. The theorems are about the mean number of critical points, so they say where critical values *can* be and not where they are; the paper's own conjecture that stochastic gradient descent converges into the band of low critical values is a conjecture and not a theorem. The bridge holds for a fully decoupled network with a redundant, uniform and spherical parameterization, which the paper calls possibly unrealistic for a network trained in practice. The experiments are on one hidden layer, on [[MNIST downsampled to ten by ten]] and on a thousand runs, and the architectures, data and optimizer of the real setting are not those of the model. And the model has no data in it at all: it says nothing about generalization, and the paper's reading of the decorrelation between training and test loss as evidence that the global minimum overfits is an interpretation of a correlation, not a result of the model.

## Relation to other ideas

This page is one of the two ways the wiki makes a loss landscape analysable: it replaces the loss by a random function. The pages that keep the network and restrict the setting are its neighbours here. [[Loss landscape]] collects what is known about the real thing; [[Critical points and saddle points]] and [[Spurious local minima]] are about which critical points exist and whether a bad one can be reached; [[Hessian spectrum]] and [[Sharpness]] measure the local geometry where this page counts the points at which the geometry is degenerate. [[Symmetries of the loss landscape]] describes the degenerate directions that make the count of critical points of a real network infinite, which is one reason the random function is easier: it has no symmetry.

The closest relative is [[Critical points of a random function concentrate on a curve of index against error]], the picture that [[dauphin2014identifying]] reviews from the physics literature: for a random error function, the critical points concentrate on a monotonically increasing curve of the error against the index fraction, so a critical point of high error is exponentially likely to be a saddle, and a local minimum is likely to have an error close to the global minimum's (Section 2). The two sources say related but different things. [[auffinger2013random]] places the lowest critical values in layers above the ground state and allows local minima in every layer up to the threshold; it does not say that a local minimum is likely to be close in value to the global minimum. The ensembles differ as well: the random error function that replica theory treats, and the polynomial on a sphere that random matrix theory treats. The two are kept as separate pages for that reason: this one counts the critical points of a specified polynomial and proves where they lie, and that one reports what the physics literature says about a random Gaussian error function.

Two further neighbours belong here. [[Jamming transition in neural networks]] is the other constraint-satisfaction reading of where the low-loss region begins, and [[Statistical mechanics of learning]] is the toolkit — the replica method, the order parameters, the typical-case analysis — that the spin-glass model comes from and that [[Spherical spin-glass Hamiltonian]] does not need, because its answer is proved by random matrix theory instead. Three things are open. Whether an optimizer enters the band of low critical values is a conjecture of [[choromanska2015loss]] in its abstract. Whether a typical landscape has as many critical points as the mean says is a question that [[auffinger2013random]] says it cannot answer without a control of the second moment (Remark 2.16). And the connection to networks rests on assumptions that [[choromanska2015loss]] calls possibly unrealistic (Section 1).
