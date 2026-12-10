---
type: concept
summary: "A single hidden layer with a continuous non-polynomial activation can approximate every continuous function on the unit cube, and a polynomial activation cannot."
home: "[[Expressivity]]"
prerequisites: ["[[Two-layer network]]"]
frameworks: []
models: ["[[Two-layer network]]"]
explains: []
status: established
review: draft
---

> [!claim]
> A network with one hidden layer approximates every continuous function on the unit cube to any accuracy, and for a continuous activation this is possible exactly when the activation is not a polynomial.

**Universal approximation** is the statement that a family of networks is dense in the continuous functions on a compact set: for every target and every accuracy there is a network in the family that is uniformly that close. It is one of the first precise answers to the question of what a network can represent, and it is where the theory of expressivity starts. The classical form, due to Cybenko, takes the activation to be a continuous sigmoid. Leshno, Lin, Pinkus and Schocken replace the sigmoid by any continuous function that is not a polynomial, and prove that a polynomial activation cannot work. The survey of [[mukerjee2026approximation]] states both results, proves the sigmoidal form, and reviews the quantitative theory that follows. All of these results are about existence with the weights chosen freely. The density theorems neither bound the number of units needed for a given target nor say that training finds the weights.

## Intuition

One unit computes $\varphi(w^\top x + b)$: a single ridge function, constant on hyperplanes perpendicular to $w$. A continuous sigmoid is a bounded function that tends to $0$ at one end and $1$ at the other, so along the direction $w$ the unit goes from one level to the other; the definition requires neither smoothness nor monotonicity. A finite sum of such units is a combination of many step-like functions at different orientations and offsets. The theorem says that, with enough of them, these combinations are dense in the continuous functions on the unit cube.

The proof does not build the steps from a grid. It argues by contradiction with functional analysis. If the one-layer networks were not dense, the Hahn–Banach theorem would give a nonzero bounded linear functional that vanished on every unit, and the Riesz representation theorem would turn that functional into a finite signed measure annihilating every $\varphi(w^\top x + b)$. For a sigmoidal activation no nonzero measure does that, so the networks must be dense; the survey gives this argument in full.

The characterization of Leshno et al. comes from the other side. A polynomial activation composed with an affine map is a polynomial of bounded degree, and a finite sum of such units is again a polynomial of bounded degree; those cannot fill the continuous functions. The converse says that this is the only obstruction among continuous activations: every non-polynomial one is universal.

## The smallest model that shows it

Take one input dimension and approximate a continuous target on an interval. A sigmoid with a large weight is nearly a step, and a sum of such steps at increasing offsets, with heights equal to the increments of the target, is a step function that follows it. Refining the partition makes the supremum error small. The survey begins with exactly this construction, for a Lipschitz target and the Heaviside activation, and uses it to show how the width grows with the Lipschitz constant over the accuracy (Theorem 2.1).

The same picture shows why an activation must be non-polynomial. A polynomial of degree $k$ stays a polynomial of degree at most $k$ when it is composed with an affine map, so no sum of such units leaves the polynomials. A continuous non-polynomial activation, by contrast, has the polynomials in the closure of its units: after smoothing by convolution if necessary, differentiating a unit repeatedly with respect to its weights produces monomials times derivatives of the activation, and no derivative of a smooth non-polynomial activation vanishes everywhere. The polynomials are dense in the continuous functions on a compact interval.

## Formal statement

The classical sigmoidal form is the first theorem. It approximates continuous targets on the unit cube in the supremum norm.

![[Single-hidden-layer networks with a continuous sigmoidal activation approximate every continuous function on the unit cube]]

The sigmoidal condition is sufficient but not necessary. The next result characterizes the continuous activations that work: exactly the non-polynomials.

![[A non-polynomial activation makes a single hidden layer a universal approximator]]

The other direction is the obstruction. A polynomial activation confines every network to the polynomials of one bounded degree.

![[A polynomial activation prevents a single hidden layer from being a universal approximator]]

Density does not say how many units are needed. For a restricted class of targets, Barron's bound makes the dependence on the width explicit and independent of the dimension.

![[A finite Barron norm gives a squared approximation error of order one over the number of units]]

## Evidence and limits

- **Existence, not learning.** The theorems choose the weights and offsets freely, with no constraint on their size. They say nothing about whether gradient descent or any other algorithm finds such a setting. The survey distinguishes qualitative universality, which guarantees that an approximating network exists, from the quantitative results that bound the error as a function of the width ([[mukerjee2026approximation]], Section 1).
- **A rate only for a smaller class.** Barron's bound gives a squared error of order $1/m$ for targets with a finite [[Barron norm]], independent of the dimension. The hypothesis is stronger than continuity, and a merely continuous target need not satisfy it. For a merely continuous target the survey states no bound of this kind; the quantitative theory is the subject of [[Approximation rates]].
- **One hidden layer only.** The theorems fix the depth at one hidden layer and let the width grow. They say nothing about depth: a deep network may need fewer units, which is the subject of [[Width-bounded universal approximation]] and [[Depth separation]].
- **The target is only continuous.** No smoothness, no bound on derivatives and no structure of the target is assumed beyond continuity on the unit cube, and the approximation is uniform on the whole cube.
- **The activation.** A continuous sigmoidal activation is sufficient. Among continuous activations, non-polynomial is necessary and sufficient. A polynomial activation cannot be universal, however many units are used. The threshold matters: Leshno et al. show by the example $\varphi(t) = \sin t$ that without an offset the non-polynomial condition is not enough, because the functions $\sin(w^\top x)$ are odd in $x$ and cannot approximate an even function such as $\cos$ on $[-1,1]$ (Section 5 of Leshno et al. (1993)).
- **The domain.** The survey states the theorem on the unit cube. The original results are stated on the unit cube by Cybenko and on every compact set by Leshno et al.; the survey's form is the unit-cube one.
- **What it does not settle.** The theorem is about the closure of the set of functions a network can compute. It does not say that the function a trained network computes is close to the target, and it does not say that a network of a practical size is close. Those are questions of [[Generalization|generalization]], optimization and [[Approximation rates]], not of universal approximation.

## Relation to other ideas

- **Exact representation.** The [[Kolmogorov-Arnold representation]] writes every continuous function of several variables as a superposition of univariate functions. Its inner univariate functions can be chosen independently of the target, but they are a different function of each coordinate, not one fixed activation applied to affine maps of the input. Universal approximation keeps one fixed activation, lets the directions of its units be free, and gives up exactness for approximation with a finite sum.
- **Rates and function classes.** Universal approximation says that the error can be made arbitrarily small; it does not say how fast. [[Approximation rates]] treats the dependence on the width, the dimension and the smoothness of the target, and [[Barron space]] is a class of targets for which a two-layer network has a rate independent of the dimension.
- **The curse of dimensionality.** The number of units needed to reach a fixed accuracy can grow exponentially with the input dimension when the target has no structure; that is the content of [[Curse of dimensionality]], and it is why universality alone does not explain why networks work in high dimension.
- **Depth.** A single hidden layer is universal, but it may need many units. [[Width-bounded universal approximation]] shows that deep networks of fixed, small width are also universal, the minimal width depending on the input dimension, and [[Depth separation]] gives functions that a deep network computes compactly but a shallower one needs exponentially many units to approximate.
- **Other architectures.** The same question is asked for sequence models on [[Expressivity of transformers]]: there the target is a map between sequences, and the size of the model plays the role of the width. The universal approximation theorem is the scalar, one-hidden-layer case that those results generalize.
