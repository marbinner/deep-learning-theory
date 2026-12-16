---
type: foundation
aliases: [Kac–Rice formula]
summary: "Counting the critical points of a random function by an integral, the tool behind the complexity of spin-glass landscapes."
home: "[[Foundations]]"
prerequisites: ["[[Gaussian processes]]"]
review: draft
---

> [!claim]
> For a smooth random function, the mean number of critical points in a region, of a given index and in a given level set, is an integral over the region of the probability density of the gradient at zero times the expected absolute determinant of the Hessian conditioned on the gradient vanishing, and the same identity applied to a random field counts the measure of its level sets.

The **Kac-Rice formula** turns a count of solutions of a random equation into an integral. The equation is a random field $F(\theta)$ equal to a level $y$, or the gradient of a random objective equal to zero; the count is the number of solutions, or the measure of the level set, averaged over the randomness of the field. The integrand is the probability density that the equation holds at a point, multiplied by the expected Jacobian of the equation there — the absolute derivative for a one-dimensional level crossing, or the absolute Hessian determinant for a critical point. Kac used the one-dimensional form for the real roots of a random polynomial and Rice for the zeros of a random signal ([[berzin2022kac]], Chapter 1); the survey of [[berzin2022kac]] develops the general form for vector-valued random fields from the coarea formula. In high-dimensional landscapes the critical-point form is the step that converts a random objective into an integral over the spectrum of its Hessian, as in [[bray2007statistics]] and [[auffinger2013random]]. This page states the identity and its critical-point specialization, and says where the rest of the wiki uses them.

## Definition

The object is an identity for the mean measure of the level set of a random field. It is stated once, as a definition, from the survey [[berzin2022kac]].

![[Kac-Rice formula for level sets]]

On the left is the expected $(p-q)$-dimensional Hausdorff measure of the regular level set of $F$ at the level $y$; for $p = q$ this is the expected number of solutions of $F(\theta) = y$. On the right, $\rho_{F(\theta)}(y)$ is the density of the random vector $F(\theta)$ at $y$, and the conditional expectation is the mean volume distortion of $F$ at $\theta$, the Jacobian factor $\bigl(\det(\nabla F(\theta)\nabla F(\theta)^\top)\bigr)^{1/2}$. The formula holds for almost every level $y$ under the hypotheses stated; [[berzin2022kac]] gives stronger conditions under which it holds for every level, in particular for level zero (Chapter 3).

The critical-point form is the specialization $q = p$ with $F = \nabla_\theta \mathcal{L}$ and $y = 0$ for an objective $\mathcal{L}: D \subset \mathbb{R}^p \to \mathbb{R}$. The level set $\mathcal{C}_F(0)$ is then the set of critical points at which the Hessian $H(\theta) = \nabla_\theta^2\mathcal{L}(\theta)$ has full rank, the zero-dimensional Hausdorff measure is counting measure, $\nabla F(\theta) = H(\theta)$, and $(\det(H(\theta)H(\theta)^\top))^{1/2} = \lvert\det H(\theta)\rvert$. Applying [[Kac-Rice formula for level sets]] gives the identity for almost every level $y$; at the fixed level $y = 0$, under the all-level hypotheses of Chapter 3 (Proposition 6 or Theorem 7.2) of [[berzin2022kac]], it gives

$$\mathbb{E}\bigl[\#\{\theta \in D : \nabla_\theta \mathcal{L}(\theta) = 0,\ \det H(\theta) \neq 0\}\bigr] = \int_D \rho_{\nabla_\theta\mathcal{L}(\theta)}(0)\,\mathbb{E}\bigl[\lvert\det H(\theta)\rvert \bigm| \nabla_\theta \mathcal{L}(\theta) = 0\bigr]\,\mathrm{d}\theta .$$

## The smallest model that shows it

> [!notation]
> - $\rho$ — a probability density of a random vector at a value: here the density of the field or of its gradient at the value shown.

In one dimension the formula is the counting of level crossings. Take $p = q = 1$ and a smooth random process $F$ on the interval $[0,1]$. For almost every level $y$ (or for a fixed $y$ under the all-level hypotheses of Chapter 3), the Jacobian factor is the absolute derivative, and the formula reads

$$\mathbb{E}\bigl[\#\{t \in [0,1] : F(t) = y\}\bigr] = \int_0^1 \rho_{F(t)}(y)\,\mathbb{E}\bigl[\lvert F'(t)\rvert \bigm| F(t) = y\bigr]\,\mathrm{d}t .$$

This is Eq. (2) of [[berzin2022kac]] in the scalar case, and for a Gaussian process at level zero it is the form in which [[berzin2022kac]] writes Kac's count of the real roots of a random polynomial: the density of the pair and the absolute derivative are integrated over the derivative (Chapter 1). The derivative is what makes the integral count points rather than measure intervals: where the process is flat, the weight is small.

## Facts used in this wiki

Two published statements give the critical-point form in the two settings the rest of the wiki uses.

The first is the identity before averaging, for a smooth random field on Euclidean space. [[bray2007statistics]] write the number of critical points of a given value and index as an integral of delta functions of the gradient and the value, weighted by the absolute Hessian determinant.

![[Generalized Kac-Rice formula for critical points]]

The delta functions select points where the gradient vanishes, the value equals the chosen level and the Hessian has the chosen index, and $|\det H|$ compensates for the change of variables from points to values of the gradient. Then [[bray2007statistics]] take the expectation using the translational invariance of their Gaussian field and the joint law of the value and Hessian at a point (Eqs. (3)–(7)); the evaluation of the resulting integral at a saddle point is the heuristic result [[The index of a critical point of a Gaussian field grows with its energy]].

The second is the proved form on a sphere for a centred Gaussian field. [[auffinger2013random]] state a lemma with the regularity conditions under which the expectation of the count of critical points of a given index in a level set is an integral over the sphere of the density of the gradient at zero times the conditional expectation of the absolute Hessian determinant.

![[Kac-Rice formula for critical points on a sphere]]

On the sphere the Hessian is the covariant one, and the formula counts points of the sphere at which the gradient vanishes and the index and value lie in the chosen sets. [[auffinger2013random]] verify the hypotheses for the [[Spherical spin-glass Hamiltonian]], condition on the value of the field, and identify the conditional law of the Hessian with a shifted matrix of the Gaussian orthogonal ensemble (Lemma 3.2); the resulting expectation over the eigenvalues is the central identity of their Theorem 2.1, and its large-deviation analysis gives [[The mean number of critical points of the spherical spin glass grows at an explicit exponential rate]].

## Evidence and limits

**Regularity is required.** The Kac-Rice formula is stated for random fields whose sample paths are smooth enough for gradients and Hessians to exist and for their densities to be defined. The survey [[berzin2022kac]] writes the hypotheses explicitly in Chapter 2 and Chapter 3, and notes in Chapter 1 that the formula does not hold with non-differentiable trajectories; for those, it describes approximating the field by a smoothing and taking the formula of the smoothed field to a limit. The sphere lemma of [[auffinger2013random]] adds a non-degeneracy condition on the joint distribution of the gradient and Hessian and a modulus-of-continuity condition on the covariances of the Hessian entries (Lemma 3.1).

**Almost every level is weaker than every level.** The basic form of [[berzin2022kac]] holds for almost every level; applications often need a fixed level such as zero or a prescribed value, and the survey devotes Chapter 3 to conditions under which the identity holds for all levels. Proposition 4 of the survey gives the almost-every-level version quoted above, and Proposition 6 and Theorem 7.2 give the all-level versions.

**The formula gives a mean, not a typical landscape.** The sphere statement is an identity for the expected number or mean count, while the generalized Kac-Rice formula is an identity for the random count before averaging; an integral of an expectation does not by itself say how many critical points a single draw has. [[auffinger2013random]] says that it would need a concentration result, for instance through a control of the second moment, to reach statements about a typical landscape (Introduction and Remark 2.16). [[bray2007statistics]] evaluates the functional integrals for the mean number of critical points by saddle point (the paragraph after Eq. (20)).

## Where it is used

- [[Saddle points in high dimensions]] uses the critical-point counts of [[bray2007statistics]] and [[auffinger2013random]] to rank critical points by value and index; both counts rest on the formula on this page.
- [[Spin-glass models of loss landscapes]] states the complexity and the layered structure of the critical values of the spherical spin glass, which [[auffinger2013random]] computes by [[The mean number of critical points of the spherical spin glass grows at an explicit exponential rate|the Kac-Rice identity of Theorem 2.1]] and the large-deviation principle for the Gaussian orthogonal ensemble.
- [[The index of a critical point of a Gaussian field grows with its energy]] is the saddle-point evaluation of the generalized formula of [[bray2007statistics]].
- [[Critical values of bounded index of the spherical spin glass lie in a band]] and [[The lowest critical values of the spherical spin glass are ordered in layers by index]] are consequences of the same Kac-Rice count of [[auffinger2013random]].
