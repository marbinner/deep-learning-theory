---
type: concept
summary: "Why critical points of high-dimensional landscapes are mostly saddles: the index of a typical critical point grows with its error, and a local minimum has to sit near the bottom of the landscape."
home: "[[Optimization]]"
prerequisites: ["[[Loss landscape]]", "[[Critical point]]"]
frameworks: ["[[Random matrix theory]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> In a high-dimensional landscape a critical point is a local minimum only if none of its many curvature directions turns downward, so between the two thresholds the typical critical point is a saddle whose index grows with its error, and local minima are an exponentially small share of the critical points there.

**Saddle points in high dimensions** are the critical points that make a high-dimensional non-convex objective hard to search. The reason is a count: a non-degenerate [[Critical point|critical point]] is a local minimum exactly when the Hessian there is positive definite, and in $p$ dimensions that is a conjunction of $p$ conditions on the curvature, each of which can fail. The count has three layers here. For a centred Gaussian random field, a saddle-point calculation of [[bray2007statistics]] gives the mean number of critical points at each energy and [[Index of a critical point|index]], and says that the typical index grows with the energy. For a random function on a sphere, [[auffinger2013random]] proves that, with probability tending to one, a critical value whose index does not grow with the dimension lies in a band between the ground state and a threshold energy, so that above the threshold every critical point has, with overwhelming probability, an index that grows with the dimension. In networks, [[dauphin2014identifying]] measured the critical points of two small feedforward setups and found that they lie on an increasing curve of the error against the index fraction. None of the three is a theorem about the loss of a network trained on data, and the page keeps that gap in view.

## Intuition

The counting argument is elementary. At a critical point the Hessian is a symmetric $p \times p$ matrix, and a non-degenerate critical point is a local minimum exactly when the matrix is positive definite: every one of its $p$ eigenvalues is positive. [[dauphin2014identifying]] puts it in terms of signs: for a large Gaussian random matrix the eigenvalues follow Wigner's semicircle, with its mode and mean at zero, so an eigenvalue is positive or negative with probability one half, and the chance that all the directions around a critical point lead upward is exponentially small in the number of dimensions unless the critical point is the global minimum or stands at an error level close to it (Section 2). The paper's summary of the counting is that as the dimension grows it becomes exponentially unlikely to pick all eigenvalues with one sign, and therefore most critical points are saddle points (Section 2).

[[bray2007statistics]] makes the picture quantitative. The Hessian at a critical point of a Gaussian field, conditioned on the value of the field there, is a Gaussian orthogonal ensemble shifted by an amount set by that value, so its eigenvalue density is Wigner's semicircle with a shift. At the global minimum the shift is far enough to the right that the whole semicircle lies above zero. As the energy rises the spectrum moves left, eigenvalues cross zero, and the fraction of negative directions grows; above an upper threshold the typical critical point is a local maximum, with the whole spectrum below zero (Eqs. (22)–(33) and the paragraph before Eq. (34)). The mean number of critical points at a given energy and index is itself exponential in the dimension, so the mean number of saddles in the ensemble is exponentially large (Eq. (23)).

The same picture has a lower threshold. Below a critical energy the shift is far enough right that the index fraction freezes at zero, and the typical critical point there is a local minimum; the paper says that generically most minima are at the most probable energy of the minima but that it is only below the critical energy that minima are the dominant critical points ([[bray2007statistics]], the paragraph ending at Eq. (31)). What this says is not that minima are rare in absolute terms — the complexity of the minima is a rate of its own (Eq. (31)) — but that they sit at the bottom, and that a typical critical point between the thresholds is a saddle, with more negative directions the higher its energy, up to the upper threshold above which all critical points are maxima. The spherical spin glass is a different model, for which [[auffinger2013random]] proves the band stated in the Formal statement section (Theorem 2.14).

## The smallest model that shows it

The mechanism needs no randomness, and a separable function makes the counting exact. The derivation is an original statement note, [[A separable quartic has exponentially more critical points than minima]]: for

$$\mathcal{L}(\theta)=\frac{1}{4}\sum_{j=1}^{p}\left(\theta_j^2-1\right)^2$$

it counts $3^p$ critical points and $2^p$ local minima, so that the minima are a share $(2/3)^p$ of the critical points and the typical critical point has about $p/3$ negative directions; the proof is in the note. The point is the conjunction: a minimum requires every coordinate to sit in one of two wells, while a saddle needs only one coordinate to sit at the origin. The share of minima falls geometrically because the conditions are independent across coordinates; in a random landscape the same conjunction is what the shifted semicircle of [[bray2007statistics]] computes, and the Kac–Rice formula counts the points that satisfy it.

The order-two spherical spin glass is the smallest random model of the same thing. Its Hamiltonian is a quadratic form in a matrix of the Gaussian orthogonal ensemble on the sphere, and its $2p$ critical points are the eigenvectors of the matrix, counted with their antipodes. Their [[Index of a critical point|indices]] are their positions in the spectrum — Theorem 2.1 relates a critical point of index $k$ to the $k$-th eigenvalue, and Remark 2.3 identifies the $2p$ critical points with the eigenvectors — so the two points of the lowest eigenvector are the minima, the two points of the highest are the maxima, and the remaining $2p-4$ critical points are saddles ([[auffinger2013random]], Theorem 2.1 and Remark 2.3). The count is linear in the dimension because the model is quadratic, but the geometry is the one the count predicts: only the bottom of the spectrum is a minimum.

## Formal statement

Three statements from the sources give the picture, one for each way of knowing it. The quantity they are about is the index.

![[Index of a critical point]]

The first statement is the calculation for the Gaussian field. It is a saddle-point evaluation and not a theorem, and it is the source of the curve of the index against the energy that the rest of the page uses ([[bray2007statistics]], Eqs. (22)–(34)).

![[The index of a critical point of a Gaussian field grows with its energy]]

The statement says that a typical critical point between the two thresholds is a saddle, and that the fraction of directions in which the field falls grows with its energy up to the upper threshold above which all critical points are local maxima. It does not say that the field has no local minima high up, and it is about the mean number of critical points at each energy, not about a typical field: [[bray2007statistics]] gives no concentration result.

The second statement is proved, for a random function on a sphere. It bounds the energy at which a critical value of an index that does not grow with the dimension can occur.

![[Critical values of bounded index of the spherical spin glass lie in a band]]

Read as a statement about saddles, the theorem says that, with probability tending to one, above the threshold energy a critical point cannot have an index that stays bounded: every critical value above the band belongs to a critical point whose index grows with the dimension. It does not say how fast the index grows, and it does not say that the index fraction is bounded away from zero; that is what the Gaussian-field calculation adds, with its explicit curve. The theorem is about the first moment of the count, and [[auffinger2013random]] says that without a control of the second moment it cannot be turned into a statement about a typical landscape (Remark 2.16).

The third statement is a measurement. It takes the curve that the Gaussian-field calculation predicts and looks for it in the critical points of two trained networks.

![[Critical points found in trained networks lie on a curve of index against error]]

The measurement finds the curve qualitatively: the critical points concentrate along an increasing curve of the error against the index fraction, and the Hessian spectrum shifts to the left as the error grows ([[dauphin2014identifying]], Section 3). It is two small network setups and a Newton search from chosen starting points, and the source says that the eigenvalues are not exactly semicircular.

## Evidence and limits

**Proved.** [[Critical values of bounded index of the spherical spin glass lie in a band]] is [[auffinger2013random]]'s Theorem 2.14, with Theorem 2.12 for the lower end of the band, and it rests on the Kac–Rice identity of Theorem 2.1 and the large-deviation principle for the eigenvalues of the Gaussian orthogonal ensemble. The count behind it is [[The mean number of critical points of the spherical spin glass grows at an explicit exponential rate]], which gives the exponential rate of the mean number of critical points of a fixed index and below a level. Both are about the Hamiltonian of the spherical spin glass, a random polynomial on a sphere, and not about a network.

**Heuristic.** The curve of the index against the energy for a Gaussian field is [[bray2007statistics]]'s saddle-point evaluation of the Kac–Rice integral, reviewed for this subject by [[dauphin2014identifying]] (Section 2). It is not a theorem, and the paper does not prove that the mean count is attained by a typical field. [[dauphin2014identifying]] attributes the exponential rarity of high-error local minima to other works on fields superimposed on a quadratic surface, which this wiki has not opened.

**Observed.** [[Critical points found in trained networks lie on a curve of index against error]] is the measurement of [[dauphin2014identifying]], Section 3: a single-hidden-layer multilayer perceptron trained by the saddle-free Newton method on a downsampled MNIST and three-layer tanh networks trained by stochastic gradient descent on a downsampled CIFAR-10, with the critical points found by Newton's method. What is found is where the Newton search converged from the starting points that were tried, and the source reports that the eigenvalue distribution shifts to the left with the error but is not exactly semicircular (Section 3).

**Where the results do not reach.** No statement on this page is about the loss of a network trained on data: the Gaussian field of [[bray2007statistics]] has no data, target or architecture in it, and the spherical spin glass of [[auffinger2013random]] is a random polynomial. The measurement of [[dauphin2014identifying]] is on two small network setups, and it does not say that the curve is exact for a network or that it holds for other datasets, widths and optimizers. The theorem is a statement about the mean number of critical points of a random function, and above the threshold it says only that the index grows, not how large the fraction of negative directions is. And nothing on this page is about what an optimizer does when it reaches a saddle; that is the subject of [[Critical points and saddle points]].

## Relation to other ideas

[[Loss landscape]] is the parent subject: the global shape of the objective, of which this page studies the points where the gradient vanishes and the curvature has a sign. [[Random matrix theory]] is the tool behind the counts: the Hessian at a critical point is a shifted Gaussian orthogonal ensemble, and the semicircle of its eigenvalues gives the index fraction, in [[bray2007statistics]] as a saddle-point integral and in [[auffinger2013random]] as the large-deviation rate of a theorem. [[Critical points and saddle points]] is the other half: it states the measure-zero result that gradient descent from almost every initialization avoids strict saddles, and the construction on which plain gradient descent nevertheless takes exponentially many steps to escape a chain of them. The two pages are about different quantities, the index of a critical point here and the measure of a set of initializations there, and neither implies the other.

[[Spurious local minima]] asks whether a bad local minimum can exist and be reached, which is the question that the count of saddles does not answer. [[Spin-glass models of loss landscapes]] is the page that carries the counting for the spherical spin glass, including the band and the layered structure of the lowest critical values; this page states the band from the "saddle" side, as the reason a high critical point has a growing index. [[Hessian spectrum]] is the curvature at a point, the semicircle bulk and the outliers, and [[Sharpness]] is the single largest eigenvalue of the Hessian that sets the largest stable step. [[Symmetries of the loss landscape]] explains why the critical points of a network are not isolated, whereas the random field has no symmetry. [[Saddle-to-saddle dynamics]] is where the plateaus that a saddle produces appear in a training trajectory.

What is open, as the sources state it: whether the mean counts of the spherical spin glass are typical of a landscape, which [[auffinger2013random]] says needs a control of the second moment it does not have (Remark 2.16). The measurement of the curve in a trained network is limited to the two small setups that [[dauphin2014identifying]] measured; whether the same curve describes other networks and datasets is not settled by these sources.
