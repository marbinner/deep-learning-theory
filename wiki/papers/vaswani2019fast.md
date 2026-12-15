---
type: paper
title: "Fast and Faster Convergence of SGD for Over-Parameterized Models and an Accelerated Perceptron"
authors: ["Sharan Vaswani", "Francis Bach", "Mark Schmidt"]
year: 2019
venue: "Proceedings of the Twenty-Second International Conference on Artificial Intelligence and Statistics, PMLR 89:1195-1204"
arxiv: "1810.07288"
summary: Proves convergence rates for constant-step-size SGD under strong and weak growth conditions, relates the conditions to interpolation, and bounds mistakes of an accelerated perceptron.
review: draft
---

## What it shows

- States the strong growth condition (SGC) $\mathbb{E}_z \lVert \nabla_\theta \ell_z(\theta) \rVert^2 \le \rho \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^2$ for an unbiased stochastic gradient and its finite-sum form; it implies that every per-example gradient vanishes where the full gradient does (Section 2, Eqs. (1)-(2)).
- Proves that under the SGC, constant-step-size SGD with Nesterov acceleration reaches the deterministic accelerated rates for strongly convex (Theorem 1) and convex (Theorem 2) smooth objectives.
- Proves that under the SGC and smoothness alone, constant-step-size SGD with $\eta = 1/(\rho U)$ finds a first-order stationary point at rate $O(1/k)$ (Theorem 3), and under the additional Polyak–Łojasiewicz inequality converges linearly (Theorem 4).
- Defines the weak growth condition (WGC) $\mathbb{E}_z \lVert \nabla_\theta \ell_z(\theta) \rVert^2 \le 2\rho U [\mathcal{L}(\theta) - \mathcal{L}(\theta^\star)]$ and shows that constant-step-size SGD attains the deterministic rates under it, linearly for strongly convex objectives (Theorem 5) and at rate $O(1/k)$ with averaged iterates for convex ones (Theorem 6).
- Proposition 2 shows that a convex finite sum of smooth losses for a model that interpolates the data satisfies the WGC with constant $\rho = \Lambda/U$, where $\Lambda$ is the largest per-example smoothness constant; Section 6.2 gives the SGC for the squared-hinge loss on linearly separable data with finite support (Lemma 1), which yields a perceptron mistake bound (Section 7).
- Reports experiments on synthetic linearly separable data and on CovType and Protein with RBF features (Section 8).

> [!notation]
> - $\rho$ — the constant of the strong or weak growth condition.
> - $z$ — the random variable selecting the example or noise draw of a stochastic gradient.
> - $U$ — the smoothness constant of the training objective. The source writes it `L`.
> - $\Lambda$ — the largest smoothness constant among the per-example losses. The source writes it `L_{\max}`.

## Limits

- The convergence rates assume a constant step size chosen from constants of the objective and the growth condition; the paper introduces the weak growth condition as a more practical relaxation of the strong growth condition (Introduction, Section 5).
- The non-convex guarantee is for the minimum gradient norm encountered over the first $k$ iterates, not for the last iterate or a global minimum; the PL linear rate additionally assumes the PL inequality.
- The perceptron bound needs linearly separable data with finite support and a margin, which is stronger than the general interpolation property.
- The experiments measure training loss on small subsamples with linear or RBF-feature models, not deep networks.
