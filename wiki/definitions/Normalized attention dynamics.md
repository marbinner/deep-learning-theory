---
type: definition
kind: object
summary: "The evolution of token directions on the sphere under a common attention velocity field divided by a normalization-dependent speed-regulation factor."
axis: architecture
source: "[[karagodin2025normalization]]"
locator: "Section 2.3, Eq. (NA) and Table 2"
review: draft
---

Write each token vector as $x_j(t) = r_j(t)\,z_j(t)$ with direction $z_j(t) \in \mathbb{S}^{d-1}$ and radius $r_j(t) > 0$. The **normalized attention dynamics** are the evolution of the directions $z_1(t), \dots, z_N(t)$ under

$$\dot{z}_j(t) = \frac{1}{s_j(t)}\,\mathsf{P}_{z_j(t)}\,A_j^t(z_1(t), \dots, z_N(t)), \qquad j = 1, \dots, N,$$

where $\mathsf{P}_{z}$ is the orthogonal projection onto the tangent space of the sphere at $z$, $A_j^t$ is the attention vector

$$A_j^t(z_1, \dots, z_N) = \frac{1}{Z_j}\sum_{k=1}^{N} V z_k\,\exp\bigl(\beta\langle Q z_j, C z_k\rangle\bigr), \qquad Z_j = \sum_{k=1}^{N}\exp\bigl(\beta\langle Q z_j, C z_k\rangle\bigr),$$

and $s_j(t)$ is a speed-regulation factor. The schemes of the source have the following factors:

- **Post-LN:** $s_j(t) = 1$;
- **Pre-LN:** $s_j(t) = r_j(t)$;
- **Mix-LN:** $s_j(t) = 1$ for $t \le \tau$ and $s_j(t) = r_j(t)$ for $t > \tau$;
- **Peri-LN:** $s_j(t) = r_j(t)\,\lVert A_j^t \rVert$;
- **nGPT:** $s_j(t) = \alpha_t^{-1}\,\lVert A_j^t \rVert$;
- **sqrt-scaling:** $s_j(t) = \sqrt{t+1}$.

The choice of scheme also determines a radial equation for $r_j(t)$; for Post-LN, nGPT and sqrt-scaling the radii are constant, while for Pre-LN, Mix-LN and Peri-LN they grow according to the corresponding table of the source.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $z_j(t)$ — the unit direction of token $j$ at time $t$; the source writes `\theta_j`.
> - $r_j(t)$ — the radial magnitude of token $j$ at time $t$.
> - $s_j(t)$ — the speed-regulation factor of token $j$ at time $t$.
> - $A_j^t$ — the attention velocity vector of token $j$ at time $t$.
> - $Z_j$ — the attention normalizer of token $j$, the sum of exponential scores.
> - $\mathsf{P}_{z}$ — the orthogonal projection onto the tangent space of the sphere at $z$.
> - $Q$ — the query matrix.
> - $C$ — the key matrix; the source writes `K`.
> - $V$ — the value matrix.
> - $\beta$ — the inverse temperature of the self-attention: the scale of the inner products in the softmax weights.
> - $\tau$ — the switchover time of Mix-LN.
> - $\alpha_t$ — the trainable time-dependent scale of nGPT.

```quote
Interestingly, when tracking only the directional components
$\theta_{1}(t),\ldots,\theta_{n}(t)\in\mathcal{S}^{d-1}$,
all normalization rules give rise to interacting particle systems
evolving on the sphere, governed by a common velocity field but subject
to distinct, rule-dependent speed-regulation mechanisms.
Note that this does not imply the particles follow the same trajectories
at different speeds; indeed the speed parameter has a significant impact on the trajectories. More specifically, directions $\theta_{1},\ldots,\theta_{n}\in{\mathcal{S}}^{d-1}$ undergo the normalized attention dynamics given by

$$\boxed{\;\dot{\theta}_{j}(t)=\frac{1}{s_{j}(t)}\,\mathbf{P}_{\theta_{j}(t)}\,A^{t}_{j}(\Theta(t))\;}$$

(NA)

where $\Theta(t)=[\theta_{1}(t),\ldots,\theta_{n}(t)]$ and we recall that $\mathbf{P}_{\theta}=I_{d}-\theta\theta^{\top}$ is the projection from $\mathbb{R}^{d}$ to the tangent space of the sphere at $\theta$. [...]

Table 2: Speed regulation factors

$s_{j}(t)$
$\dot{r}_{j}(t)$

Post-LN
$1$
$0$

Pre-LN
$r_{j}(t)$
$\langle\theta_{j}(t),A^{t}_{j}(\Theta(t))\rangle$

Mix-LN
${\rm 1}\kern-2.40005pt{\rm I}_{t\leq\tau}+r_{j}(t){\rm 1}\kern-2.40005pt{\rm I}_{t>\tau}$
$\langle\theta_{j}(t),A^{t}_{j}(\Theta(t))\rangle{\rm 1}\kern-2.40005pt{\rm I}_{t>\tau}$

Peri-LN
$r_{j}(t)\|A^{t}_{j}(\Theta(t))\|$
$\langle\theta_{j}(t),A^{t}_{j}(\Theta(t))\rangle/\|A^{t}_{j}(\Theta(t))\|$

nGPT
$\alpha_{t}^{-1}\|A^{t}_{j}(\Theta(t))\|$
$0$

sqrt-scaling
$\sqrt{t+1}$
$0$
```

## Remarks

- The source derives this formulation by separating the direction and magnitude of each token: all normalization schemes induce the same attention vector on the directions and differ only in the factor $s_j(t)$ and the radial equation ([[karagodin2025normalization]]).
- Under Post-LN the projection keeps the tokens on the sphere and the factor is one, recovering the [[self-attention flow of tokens on the sphere]] when $Q = C = V = I_d$.
- The source's `\theta_j` is written $z_j$ here because $\theta$ is reserved for the trainable parameters.
