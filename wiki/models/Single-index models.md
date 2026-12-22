---
type: model
summary: "Targets that depend on the input through one direction, the simplest setting in which a feature must be found."
home:
  - "[[Feature learning]]"
  - "[[Model systems]]"
prerequisites: []
frameworks: []
explains: []
review: draft
---

> [!claim]
> In a single-index model the labels depend on a $d$-dimensional input through one unknown direction, so the learner's only problem is to find that direction; the population loss is then a function of the correlation with the direction alone, and [[benarous2021online]] shows that online SGD's sample complexity is set by the degree of its first non-zero term at zero correlation.

> [!notation]
> - $\varepsilon$ — the additive noise of the label.
> - $\kappa$ — the information exponent of the target.

## Definition

The target of the model.

![[Single-index models (definition)]]

In words, $y = q(v_\star^\top x) + \varepsilon$: a link function $q$ of the projection of the input on one unknown unit direction $v_\star$, plus additive noise. The conditions the results below need are [[Isotropic Gaussian covariates]] for the input and [[Single-index target with additive noise]] for the link and the noise; the loss is the [[Squared loss]].

The source names the model "a single-index model", among "teacher-student network" and "a special class of generalized linear models" (Section 2.1); the labels depend on the input only through the one-dimensional projection $v_\star^\top x$ ([[Single-index models (definition)]]). At a random initialization the correlation of the learner's parameter with $v_\star$ is of order $d^{-1/2}$ ([[benarous2021online]], Section 1.1: a uniform random choice of direction has correlation of order $d^{-1/2}$ with the truth, and the probability of weak recovery with a random choice is exponentially small in $d$).


## Why theory uses it

Three things make the setting the simplest one in which a feature must be learned ([[benarous2021online]], Section 2.1).

First, the target is a network: the source presents the model as supervised learning for a single-layer network with activation function $f$ and unknown direction $v_0$, which it calls a teacher-student network or a single-index model (Section 2.1); here the link $q$ is that activation function.

Second, on isotropic Gaussian inputs the population loss of the squared error is a function of the correlation with $v_\star$ alone, with an explicit Hermite expansion ([[The information exponent of a single-index target is its first non-zero Hermite degree]]). Every theorem about the target's recoverability is then a statement about one function of one variable, and the difficulty of the problem is read off from that function at zero correlation.

Third, the difficulty has one name. The [[Information exponent (definition)]] is the degree of the first non-zero derivative of the population loss at zero correlation, which the source requires to be negative, and for this target it is the degree of the first non-zero Hermite coefficient of the link. The source's two main theorems turn it into a threshold on the number of samples: online SGD recovers $v_\star$ above the threshold and fails below it, with the same threshold in both, up to logarithmic factors; for $\kappa = 1$ the two hold only as $\alpha_d \to \infty$ and $\alpha_d \to 0$ respectively (Theorems 1.3 and 1.4, Remark 1.6).

## What it reproduces

**The thresholds of the information exponent.** For the target above, Gaussian inputs and the squared loss, the two theorems of [[benarous2021online]] read as follows. Write $n = \alpha_d\, d$ for the number of samples.

![[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]]

![[Online SGD fails below the information-exponent threshold]]

The threshold is constant when the information exponent $\kappa$ is one, $\log d$ when it is two, and $d^{\kappa-2}$ when it is at least three: the sample complexity of online SGD is linear, quasi-linear and polynomial in the dimension according to the Hermite expansion of the link. For $\kappa \ge 2$ almost all of the samples are spent reaching a constant correlation at all; from there, descent to full correlation takes $O(d)$ further steps whatever $\kappa$ is ([[benarous2021online]], Theorem 1.5).

**What the exponent is, for this target.** The link's Hermite coefficients decide the threshold.

![[The information exponent of a single-index target is its first non-zero Hermite degree]]

So a linear link (Adaline), a sigmoid and a ReLU have exponent one and are found with linearly many samples; the quadratic link of smooth phase retrieval has exponent two and needs a quasi-linear number; the Hermite polynomial of degree $k$ has exponent $k$ ([[benarous2021online]], Section 2.1). The source notes that small changes of the link change the exponent and with it the sample complexity: $f(x) = x^3$ has exponent one, while $f(x) = x^3 - 3x$, which mixes the degrees one and three with opposite signs, has exponent three and needs $\Omega(d^{3/2}\log d)$ samples just to leave the search phase (Section 2.1; the source writes the dimension `N` and states this as a lower bound).

**What repeated examples change.** The thresholds above are for fresh examples. When SGD draws its examples again and again from one sample of size proportional to $d$, a calculation in the limit $d \to \infty$ finds an overlap after a fraction of one pass, for targets on which fresh examples give none in order $d$ steps. What counts is then the [[Generative exponent|generative exponent]] and not the information exponent.

![[Repeated passes give an overlap within a fraction of an epoch where fresh examples give none]]

If the generative exponent is two or more, as in phase retrieval, full-batch gradient descent does not find the direction in any fixed number of steps ([[Gradient descent on a reused sample stays uncorrelated with the hard directions for any fixed number of steps]]). In simulations with at most 1000 steps it begins to succeed near a ratio $n/d$ at which the Hessian of the training loss is predicted to gain a negative direction:

![[Phase retrieval by gradient descent begins to succeed near the predicted Hessian threshold]]

**Feature learning in a two-layer network on this target.** [[moniri2023theory]] ask what one gradient step on the first layer of a two-layer network does when the teacher is a single-index model. Its Theorem 3.1, quoted in the note below, says the trained feature matrix is the untrained one plus one spike per polynomial degree of the activation against the corresponding Hermite coefficient of the estimated direction, and its equivalence theorems turn the spikes into exact limits of the training loss and the test error. The result is for a two-step rule with sample splitting, in the proportional asymptotic regime.

![[One gradient step adds a spike per degree to the feature matrix]]

**Beyond Gaussian inputs.** [[young2026when]] ask whether the Gaussian rate of spherical online SGD survives when the inputs are independent but not Gaussian, for which directions, laws and activations, at information exponent one. Its first result is the incoherence bound of Bruna et al.'s conjecture, proved for spherical SGD under any product law and any spread target; the second proves the Gaussian rate for any spread target under any product law; the third replaces the spread requirement by a dimension-free condition for symmetric laws, and the last two delimit it: a sparse target with a bump-concentrated activation expels the normalized update, while a convex activation restores the signal even there.

![[Spherical online SGD stays incoherent under product input laws]]

![[Spherical online SGD learns a spread single-index target at the Gaussian rate under any product law]]

![[Symmetric product laws learn every target whose direction is not concentrated on few coordinates]]

![[A sparse target with a bump-concentrated activation expels spherical online SGD]]

![[Convexity restores the signal on the one-coordinate target under Rademacher inputs]]

A second line of work asks whether the whole learning curve is the same as for Gaussian inputs. For spread-out weights and order $d$ steps it is, in the limit ([[The closed equations of online SGD do not depend on the noise distribution for spread-out weights]]). Two examples of [[gheissari2025universality]] show the limits of this. The small fluctuations at the start, which decide how the overlap leaves zero, can depend on the third moment of the inputs ([[Fluctuations of online SGD around an uninformative point depend on the third moment of the inputs]]). And a start on a coordinate axis changes the limit itself ([[A start on a coordinate axis makes the limit of online SGD depend on the fourth moment of the inputs]]).

**The direction of the generalization.** [[ren2024learning]] write that when the relevant dimension of a multi-index target is one, the model "is known as the single-index model" (Section 1). Their multi-index target has $P$ orthonormal directions. They prove that online SGD on a two-layer network recovers the individual directions of an orthogonal multi-index target whose link has its quadratic term at degree two and its next non-zero Hermite coefficient at degree $L_1 \ge 3$, with both coefficients $\Omega(1)$ (Assumption 1), with a total sample complexity $\tilde O(d P^{L_1-1})$ that is near-linear in $d$; the paper's remark states that, up to logarithmic terms, this matches learning $P$ single-index models with the relevant subspace known in advance, except that the noise scales with $d$.

![[Online SGD recovers the directions of an orthogonal multi-index target]]

## What it leaves out

- **The algorithm.** The sharp thresholds are proved for online SGD, which draws a fresh sample at every step, on the unit sphere from a uniform random start. The paper expects its classification to extend to finite-rank estimation and to offline algorithms with reuse, batching and overparametrization, and expects a similar classification in the full space with, e.g., an $\ell^2$ penalty, which it leaves to future investigation (Section 1). For reuse, the calculation above and the theorem on two full-batch steps ([[Two reused-batch gradient steps learn the complement of the polynomial-invisible subspace]]) say that the information exponent no longer sets the sample size. The thresholds are asymptotic in the dimension, up to the logarithmic factors shown; the source expects those factors to be unnecessary.
- **The loss and the distribution.** The exponent and the Hermite formula are for the squared loss on isotropic Gaussian inputs. Another loss or another input distribution gives another population loss and another exponent; the source computes the exponent for generalized linear models with maximum likelihood (always one, for invertible increasing links), online PCA, spiked matrix and tensor models and two-component Gaussian mixtures (Section 2), and shows mis-specification — fitting with the wrong link — changes what is recoverable (Remark 2.3).
- **Depth.** The single-index theorems do not say what a deep network does. The two-layer results of [[moniri2023theory]] and [[ren2024learning]] assume more about their targets than the single-index theorems do. In the first: a step size growing as a power of the sample size, sample splitting, and a teacher whose direction is drawn from a standard Gaussian of variance $1/d$ in each coordinate; the paper notes that if the teacher's first Hermite coefficient vanishes, the gradient step does not change the limiting loss at all (Section 4.2). In the second: orthogonality of the directions and a link whose quadratic term is at degree two and whose next non-zero Hermite coefficient is at degree $L_1 \ge 3$, with both coefficients $\Omega(1)$. [[damian2022neural]] give a sample-complexity guarantee for a two-layer network on a low-degree polynomial target that depends on a few relevant directions, which is a single-index target when there is one direction; its page is [[Feature learning in deep non-linear networks]].
- **The finite dimension.** Nothing here is a statement about a fixed $d$ at finite sample size, and the thresholds are statements about where the dimension-dependent quantities sit, not about any particular run. The source's own simulations (its Figures 2.1–2.3, at a dimension of 3000) show that almost all of the data is used to attain a macroscopic correlation, and that the timescale changes with the information exponent, but a simulation is no proof.

## Relation to other ideas

- **Multi-index models.** [[Multi-index models]] is planned on the hubs; the conditions on its target are [[Low-degree polynomial target on a low-dimensional subspace]] and [[Orthogonal multi-index target]], and [[Online SGD recovers the directions of an orthogonal multi-index target]] is the proved extension above.
- **The leap complexity.** [[abbe2023leap]] write that the information exponent of [[benarous2021online]] is a coefficient that only applies at initialization, while the leap complexity of a multi-index target controls the whole learning trajectory through several saddles, and conjecture it sets the time of online SGD.
- **Information exponent.** The concept page [[Information exponent]] collects the definition, the two theorems and this model together.
