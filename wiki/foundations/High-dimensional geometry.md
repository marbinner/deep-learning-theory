---
type: foundation
summary: "Volumes, near-orthogonality and other ways in which high dimension defies intuition."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> In $d$ dimensions almost all of the volume of a body in isotropic position sits in a thin shell around the sphere of radius $\sqrt d$, a function that does not vary too fast on the sphere is almost constant, and two independent random directions are almost at right angles; all three are theorems with explicit bounds that improve with the dimension, not analogies from three dimensions.

**High-dimensional geometry** is the study of the shapes of sets and of the typical positions of random vectors when the dimension is large. Its facts are counter-intuitive when read against the plane: a ball is almost all surface, and two arrows drawn at random point in almost perpendicular directions. They are also the facts behind what [[gorban2018blessing]] calls the blessing of dimensionality, because they say that quantities which look like they depend on many coordinates — a norm, an inner product, a distance between two random points — are close to their averages. This page states three geometric facts that the rest of the wiki takes as background — a concentration of volume, a concentration of Lipschitz functions, and a near-orthogonality of random directions — in the form of theorems with explicit bounds. It is a foundation page: the statements are quoted from a survey and a tutorial, and the pages that need them link here instead of repeating the arguments.

## Definition

The first notion is the scaling of a convex body in which its volume is spread evenly in every direction.

![[Isotropic convex body]]

Every convex body has an isotropic position: an invertible affine map takes it there, so isotropy is a choice of coordinates rather than a restriction on the shape. What the choice fixes is the second moment of the uniform distribution on the body. Taking the trace of the identity covariance gives $\mathbb{E}\lVert u\rVert^2 = d$, so a typical draw has length of order $\sqrt d$, and that is the radius at which the statements below live. The body itself may be a cube, a simplex or an ellipsoid; isotropy says that after the map it is not long in one direction and short in another.

The second notion is about pairs of directions.

![[Near-orthogonality]]

The inner product of two unit vectors is the cosine of the angle between them, so $\varepsilon$-orthogonality says that the angle is within $\arcsin \varepsilon$ of a right angle. In the plane this is a strong condition on a pair chosen at random, since a random pair of directions has a cosine spread over the whole interval from $-1$ to $1$. The facts below say that in high dimension it is the typical case, and that exponentially many directions can be mutually almost perpendicular at once.

## Facts used in this wiki

The first fact is the general form of measure concentration. A function on the sphere that does not vary too fast — one whose change is bounded by a constant times the distance — is almost constant, in the sense that its value at a random point is close to its mean with high probability, and the probability of a deviation falls exponentially in the dimension.

![[A Lipschitz function on the sphere concentrates around its mean]]

The bound has no size in it beyond the dimension and the Lipschitz constant, so it applies to any such function at once: the distance to a fixed point, the inner product with a fixed vector, or the output of a model whose gradient is bounded. The statements that follow are the geometric facts a reader of the rest of the wiki will meet: a concentration of volume, and a near-orthogonality of directions, for one pair and then for exponentially many at once.

The second fact is the concentration of volume. It says that the mass of an isotropic body is not spread through the body but sits in a shell around the sphere of radius $\sqrt d$ — its uniform distribution has a [[Thin shell]] — with the rest of the body, the tentacles that reach beyond it, carrying almost none of it.

![[The volume of an isotropic convex body lies in a thin shell]]

The bound is a statement about volume and not about diameter: a body may reach far beyond the shell, and the theorem says that what lies there is negligible. The same arithmetic can be read off a ball, whose volume scales as the $d$-th power of its radius: the ball of radius $(1-\varepsilon)\sqrt d$ holds the fraction $(1-\varepsilon)^d$ of the volume of the ball of radius $\sqrt d$, which is $0.9^{100} \approx 2.7 \times 10^{-5}$ at $\varepsilon = 0.1$ and $d = 100$. The theorem is the statement that every isotropic body behaves like the ball in this respect; its bound is weaker than the ball's — the exponent grows like $\sqrt d$ and not like $d$ — but it still tends to zero as the dimension grows.

The third fact is about a pair of random directions.

![[Two independent random unit vectors are nearly orthogonal in high dimension]]

The probability of a deviation falls exponentially in $d$ for every fixed tolerance, so in a large dimension two independent draws are nearly orthogonal with probability close to one: at $\varepsilon = 0.1$ and $d = 1000$ the bound is $2\exp(-5) \approx 0.014$. The scale is the one the definition suggests. Two vectors of norm $\sqrt d$ have inner product of order $\sqrt d$, while each has squared norm $d$, so their cosine is of order $1/\sqrt d$; a random pair is not merely not parallel, it is close to perpendicular, and the angle tends to a right angle as the dimension grows.

The fourth statement extends the third from a pair to a set: exponentially many directions can be pairwise nearly orthogonal.

![[Exponentially many pairwise nearly orthogonal vectors exist]]

The number grows like the exponential of $\varepsilon^2 d/4$, so at $\varepsilon = 0.1$, $d = 10\,000$ and $\vartheta = 0.01$ the bound allows about $7 \times 10^9$ vectors, and the failure probability $\vartheta$ enters only through a square root of a logarithm. The statement is about a random draw of vectors, not about a set that an adversary chooses: it says that a random set of that size is pairwise nearly orthogonal with high probability, not that every set of that size is.

## What the facts do not say

The concentration of volume is a statement about a distribution, not about a particular point: a body can have a long spike and still have almost all of its volume in the shell. The concentration of a Lipschitz function is a statement about its deviations from the mean, not a bound on the function at any one point, and the near-orthogonality is a statement about independent random draws: two fixed directions that an adversary chooses can be parallel, and the bound says nothing about them.

All three facts are useful only when the distribution is genuinely high-dimensional. [[gorban2018blessing]] puts the point plainly: for the concentration and separation theorems "the probability distribution should be 'genuinely' high-dimensional", and the examples it gives are equidistributions in a ball or an ellipsoid and products of distributions with compact support and non-vanishing variance (Section 4). The paper adds that the dimension of the dataspace is not the intrinsic dimension of the data, so that a claim of high dimensionality has to be made about the latter (Section 4); this page states its facts for the ambient dimension $d$ and says nothing about data that lie on a surface of lower dimension.

## Where it is used

No other page of the wiki embeds these statements yet. They are the geometric background that the pages on high-dimensional statistics take for granted, and the places they belong are these.

- [[Concentration inequalities]] is the planned page for the probabilistic form of the same phenomenon: a function of many independent coordinates is close to its mean. The lemma of this page is the case of a function on the sphere.
- [[Curse of dimensionality]] is the counting side of the same dimension. There the number of cells of a grid multiplies with the dimension, which is what makes a smooth target expensive; here the volume of a ball concentrates in a shell.
- [[Nearly-orthogonal tokens]] is an assumption on the tokens of an attention data set that asks their inner products to be small against their squared norms. It is the near-orthogonality of this page made quantitative for one analysis.
- [[Random matrix theory]] and [[Marchenko-Pastur law]] study matrices whose rows or columns are random vectors; the sample covariance of $n$ such vectors in $p$ dimensions is the object whose spectrum the law describes. The [[High-dimensional asymptotics]] framework is the regime in which the sizes grow together.
