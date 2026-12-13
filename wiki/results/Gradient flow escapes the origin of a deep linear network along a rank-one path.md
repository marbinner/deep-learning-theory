---
type: result
summary: From a vanishing initialization, gradient flow over a deep linear network leaves the saddle at the origin along a path that is, up to a rotation, the inclusion of a width-one network.
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2022saddle]]"
locator: "Theorem 2"
assumes: ["[[Deep linear network (definition)]]", "[[Convex cost on the matrix computed by the network]]", "[[Simple largest singular value of the gradient at the origin]]", "[[Gradient flow (definition)]]", "[[Initialization at a vanishing scale]]"]
independent-of: [data, target, regime]
about: ["[[Saddle-to-saddle dynamics]]"]
models: ["[[Deep linear network]]"]
supports: ["[[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]]"]
review: draft
---

Let a [[Deep linear network (definition)|deep linear network]] of depth $L$ and width $w$ be trained by [[Gradient flow (definition)|gradient flow]] on a loss $\mathcal{L}(\theta) = C(A_\theta)$ under a [[Convex cost on the matrix computed by the network|convex cost on the matrix it computes]], from an [[Initialization at a vanishing scale|initialization at a vanishing scale]] $\alpha$, with $\theta_0$ drawn with independent standard normal entries, and suppose that the [[Simple largest singular value of the gradient at the origin|largest singular value of the gradient of the cost at the origin is simple]].

Then there is a deterministic gradient flow path $\theta^{(1)}_t$ in the space of deep linear networks of width one such that, over the draw of $\theta_0$, with probability one if $L \le 3$ and with probability at least one half if $L > 3$, there is an escape time $t_\alpha$ with

$$\theta_{t_\alpha + t} \to \mathcal{U}\bigl(\theta^{(1)}_t\bigr) \qquad \text{as } \alpha \to 0$$

for every $t$, where $\theta_t$ is the trajectory started at $\alpha \theta_0$ and $\mathcal{U}$ rotates the hidden layers and includes the network of width one into the network of width $w$ by zero weights.

```quote
Assume that the largest singular value $s_{1}$ of the gradient of $C$ at the origin $\nabla C(0)\in\mathbb{R}^{n_{L}\times n_{0}}$ has multiplicity 1. There is a deterministic gradient flow path $\underline{\theta}^{1}$ in the space of width-$1$ DLNs such that, with probability $1$ if $L\leq 3$, and probability at least $\nicefrac{{1}}{{2}}$ if $L>3$, there exists an escape time $t_{\alpha}^{1}$ and a rotation $R$ such that
```

> [!notation]
> - $\mathcal{U}$ — the map that rotates the hidden layers and includes a network of width one into the network of width $w$ by zero weights.

## Proof

In the source, Section 5.5 and Appendix C: the paths that leave the saddle fastest are compared with those of the Taylor approximation of the loss at the origin, and the optimal escape path of that approximation is the inclusion of a width-one path.

## Remarks

- The source writes the trajectory as `\theta_{\alpha}(t)`, the path as `\underline{\theta}^{1}`, and the map $\mathcal{U}$ as a rotation followed by `I^{(1\to w)}`.
- The escape time grows as the initialization shrinks: as $-\log \alpha$ for depth two and as $\alpha^{-(L-2)}$ for depth $L > 2$, so a deeper network escapes more slowly (Section 5.1).
- The probability is one half rather than one for depths above three because the source cannot rule out that the flow stays at the origin or at a saddle connected to it. It conjectures that the probability is one for every depth (Section 5.1).
- The statement is about the first jump only. What happens at the next saddle is the subject of [[Gradient flow in a deep linear network visits a sequence of saddles of increasing rank]].
