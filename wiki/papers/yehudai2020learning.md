---
type: paper
title: "Learning a Single Neuron with Gradient Methods"
authors: ["Gilad Yehudai", "Ohad Shamir"]
year: 2020
venue: "Proceedings of the 33rd Conference on Learning Theory (COLT 2020), PMLR 125:3756-3786"
arxiv: "2001.05205"
summary: Characterizes when gradient methods learn a realizable single neuron, with negative results for ReLU under product initializations and positive convergence under marginal spread and weak monotonicity.
review: draft
---

## What it shows

> [!notation]
> - $v$ — the weight vector of the target single neuron, of unit norm.
> - $F$ — the population squared risk of the trained neuron.

- Studies the realizable single neuron $x \mapsto \sigma(w^\top x)$ with target $x \mapsto \sigma(v^\top x)$, $\lVert v \rVert = 1$, squared population loss $F$, and gradient flow, gradient descent or stochastic gradient descent on the population objective (Section 1 and Section 2).
- Theorem 3.1: for the ReLU activation and any product distribution initialization of $w$, there exists an input distribution supported on the unit ball and a unit target $v$ such that with probability at least $1-\exp(-d/4)$ over the initialization, gradient flow, gradient descent and stochastic gradient descent keep $F(w_t) - \inf_w F(w) \ge 1/(8d)$ for every time step.
- Theorem 3.2: if the activation has derivative bounded below by a positive constant, the input covariance is positive definite, the input second moment is bounded and the derivative is bounded above, gradient descent from any start converges at an exponential rate to the target.
- Under marginal spread of the input distribution on the two-dimensional subspaces spanned by $w$ and target $v$, and weak monotonicity of the activation (Assumption 4.1), Theorem 4.2 shows that the gradient has positive correlation with $w - v$ when $\lVert w \rVert \le 2$ and the angle to $v$ stays away from $\pi$.
- Theorem 5.3: under Assumption 4.1, bounded input norm and bounded derivative (Assumption 5.2), and an initialization with $\lVert w_0 - v \rVert^2 < 1$, gradient flow, gradient descent and stochastic gradient descent converge; a small Gaussian initialization satisfies the initialization condition with probability close to one half (Lemma 5.1).
- Theorem 6.4: for a spherically symmetric input distribution and ReLU satisfying Assumption 4.1(1), gradient flow converges exponentially from any nonzero initialization of norm at most two whose angle to $v$ is bounded away from $\pi$; a Gaussian initialization of variance $1/d$ satisfies this with probability at least $1-\exp(-\Omega(d))$.
- Section 6.2 reports numerically that for a unit-variance Gaussian input with nonzero mean, the angle between $w_t$ and $v$ can increase before convergence, showing that angle-monotonicity analyses do not extend to such distributions.

## Limits

- The positive results are for the realizable noiseless setting with a bias-free neuron and the same activation for the target and student; they do not cover agnostic labels.
- Stochastic gradient descent is analyzed on the population loss, not on a fixed empirical sample.
- The constant-probability result relies on a random initialization close to the target; the high-probability result assumes a spherically symmetric input distribution, ReLU, and Assumption 4.1(1) (marginal spread on the two-dimensional planes), and the paper leaves high-probability convergence for non-symmetric distributions open.
