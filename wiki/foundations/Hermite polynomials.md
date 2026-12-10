---
type: foundation
aliases: [Hermite basis, Hermite expansion]
summary: The orthogonal basis of the functions of a Gaussian input, in which every square-integrable function is a sum of terms of increasing degree whose coefficients are its expected derivatives divided by factorials.
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> For a standard Gaussian input, the Hermite polynomials are the orthogonal basis of the square-integrable functions: every such function is the sum of its projections on them, the squared norm is the sum of its squared coefficients each weighted by the factorial of its multi-index, and the moment against the degree-$k$ polynomial is the expected $k$-th derivative of the function.

**Hermite polynomials** are the orthogonal polynomials of the standard Gaussian distribution. They play for functions of Gaussian inputs the role that the Fourier basis plays for periodic functions: a target or an activation is written as a sum of terms of increasing degree, each orthogonal to the others, and the coefficients say how much of the function lies at each degree. The decomposition is what several results of this wiki read: the first non-zero degree of a single-index target is its [[Information exponent]], the non-zero terms of a Boolean target on several directions are what the [[Staircase property]] is computed from, the order of the non-zero terms of a target on Gaussian or Boolean inputs is what the [[Leap complexity]] is computed from, and the coefficients of an activation are what a result on learning a polynomial target assumes not to vanish. The mathematics is developed in Chapter 11 of [[odonnell2014analysis]], where it is the Gaussian analogue of the Fourier analysis of Boolean functions, and this page states the parts the wiki uses.

## Definition

The polynomials are the probabilists' Hermite polynomials: the monic orthogonal polynomials of the standard Gaussian, where the $k$-th polynomial has degree $k$ and leading coefficient one. A polynomial of a multi-index is the product of one polynomial in each coordinate, so a term of total degree $k$ is a polynomial of degree $k$ in the input, and terms of different multi-indices are orthogonal. The polynomials are defined once in this wiki, in [[Probabilists' Hermite polynomials]], from Definition 11.29 of [[odonnell2014analysis]].

![[Probabilists' Hermite polynomials]]

The number that a function attaches to each basis element is its Hermite coefficient: the moment of the function against that polynomial, divided by the factorial of its degree. The division by the factorial is what makes the coefficient the one for which the expansion of the function is an identity rather than a sum with coefficients of the wrong size.

![[Hermite coefficient]]

A one-dimensional example shows what the factorial does. Since $\mathrm{He}_2(z) = z^2 - 1$ and $\mathrm{He}_3(z) = z^3 - 3z$, the function $z^2$ is $\mathrm{He}_2(z) + 1$, with coefficient $1$ at degree zero and $1$ at degree two, and $z^3$ is $\mathrm{He}_3(z) + 3\mathrm{He}_1(z)$, with coefficient $3$ at degree one and $1$ at degree three. A polynomial of degree $k$ has coefficients only at the multi-indices of degree at most $k$; the expansion of a general square-integrable function does not stop.

## Facts used in this wiki

The first fact is that the expansion exists for every square-integrable function and is unique: the polynomials form a complete orthonormal basis of the functions of a Gaussian input. Without it, a coefficient would be a number computed from a function with no guarantee that the function is the sum of the terms it names.

![[The Hermite polynomials are a complete orthogonal basis of the Gaussian space]]

The second fact is that the expansion preserves the inner product, so the squared norm of a function is the sum of its squared coefficients, each weighted by the factorial of its multi-index. This is how the wiki splits a quantity into the contributions of each degree: the part of a function of total degree at most $k$ is its projection on the polynomials up to that degree, and the parts of different degrees are orthogonal and add in the squared norm with those factorial weights.

![[Plancherel's identity for the Hermite expansion]]

The third fact turns a coefficient into a derivative. The expected product of a function with the polynomial of degree $k$ is the expectation of its $k$-th derivative, so the coefficient vanishes exactly when that expectation does; this is what lets a target's degrees be read from the derivatives of its link, and an activation's coefficients be read from its derivatives at the Gaussian input.

![[The moment of a function against a Hermite polynomial is an expected derivative]]

> [!notation]
> - $v$ — a direction in the input space; $v_\star$ is the direction of a single-index target.

The three facts together give the reading that the wiki uses. For a single-index target $f^\star(x) = q(v_\star^\top x)$ on Gaussian inputs, the coefficients of the link $q$ are its expected derivatives divided by the factorial of the degree, and the first degree at which one is non-zero is the target's information exponent: a linear link has exponent one, the quadratic link $z^2 - 1$ has exponent two, and a link that is itself a Hermite polynomial of degree $k$ has exponent $k$ ([[benarous2021online]], Section 2.1). For a Boolean target, the non-zero Fourier–Walsh coefficients are the terms whose supports and order define the staircase property ([[abbe2022merged]], Definitions 1 and 2); for a target on Gaussian or Boolean inputs, the order of the non-zero Hermite or Fourier–Walsh terms defines the leap complexity ([[abbe2023leap]], Section 1.1). On the side of the network, the results on learning a polynomial target assume that the activation's Hermite coefficients do not vanish up to the degree of the target ([[abbe2023leap]], Assumption 1).

## Where it is used

- [[Information exponent]] and [[The information exponent of a single-index target is its first non-zero Hermite degree]] read the exponent of a single-index target off the first non-zero coefficient of its link.
- [[Staircase property]] is a property of the non-zero Fourier–Walsh coefficients of a Boolean target, and [[Leap complexity]] a property of the order of the non-zero Hermite or Fourier–Walsh terms of a target.
- [[Single-index models]] use the expansion of a link to state their targets and the sample complexity that follows from its exponent.
- [[Multi-index models]] use the quadratic Hermite polynomial of a projection as the example in which only the subspace, and not the individual directions within it, can be identified.
- [[Smooth activation with non-vanishing Hermite coefficients]] and [[Single-index teacher with a Hermite expansion]] are conditions on the coefficients of an activation and of a target.
- [[One gradient step adds a spike per degree to the feature matrix]] writes the spikes of a gradient step through the Hermite coefficients of the activation and the components of the target.
- [[First-order phase transition at the grokking transition]] takes a target that is a sum of two odd Hermite polynomials.