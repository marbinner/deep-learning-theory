---
type: definition
kind: object
summary: "The evolution of a fixed number of tokens on the unit sphere in which each token moves towards a softmax-weighted average of all tokens, the coupling that remains of a transformer block with self-attention and normalization."
axis: architecture
source: "[[geshkovski2025mathematical]]"
locator: "Eq. (SA) and Eq. (2.6)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **self-attention flow of tokens on the sphere** is the evolution of $N$ tokens $x_1(t), \dots, x_N(t)$, unit vectors in $\mathbb{R}^d$, under

$$\dot{x}_i(t) = \mathsf{P}^{\perp}_{x_i(t)}\left( \frac{1}{Z_i(t)} \sum_{j=1}^{N} \exp\bigl(\beta \langle x_i(t), x_j(t) \rangle\bigr) \, x_j(t) \right), \qquad Z_i(t) = \sum_{k=1}^{N} \exp\bigl(\beta \langle x_i(t), x_k(t) \rangle\bigr),$$

for $i \in [N]$ and $t \ge 0$, where $\mathsf{P}^{\perp}_{x} y = y - \langle x, y \rangle x$ is the projection of $y$ onto the tangent space of the sphere at $x$, and $\beta > 0$ is the inverse temperature of the attention. The continuous index $t$ is the layer index, read as continuous time. The **unnormalized self-attention flow** is the same evolution with the partition function $Z_i(t)$ replaced by $N$,

$$\dot{x}_i(t) = \mathsf{P}^{\perp}_{x_i(t)}\left( \frac{1}{N} \sum_{j=1}^{N} \exp\bigl(\beta \langle x_i(t), x_j(t) \rangle\bigr) \, x_j(t) \right).$$

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $\beta$ — the inverse temperature of the self-attention: the scale of the inner products in the softmax weights.
> - $Z_i(t)$ — the partition function of token $i$ at time $t$, the normalizer of its attention weights.
> - $\mathsf{P}^{\perp}_{x}$ — the orthogonal projection onto the tangent space of the sphere at $x$.

```quote
To illustrate our conclusions as pedagogically as possible,
throughout the paper we focus on a simplified scenario wherein the parameter matrices $(Q,K,V)$ are constant, and even all equal to the identity unless stated otherwise, resulting in the dynamics

(SA)

$$\dot{x}_{i}(t)=\bm{\mathsf{P}}^{\perp}_{x_{i}(t)}\left(\frac{1}{Z_{\beta,i}(t)}\sum_{j=1}^{n}e^{\beta\langle x_{i}(t),x_{j}(t)\rangle}x_{j}(t)\right)$$

for $i\in[n]$ and $t\geq 0$ and, as before
```

## Remarks

- The source derives the flow from a transformer block in which layer normalization divides each token by its norm and the trained scale is the identity, so that the tokens stay on the sphere, and the feed-forward layer is omitted; the flow is the continuous-depth limit of that block. It is the source's Eq. (SA) and Eq. (2.6), and the unnormalized variant is its Eq. (USA).
- The tokens are the particles of the flow, and the words are the source's: "We use the words 'token' and 'particle' interchangeably." The weight that token $i$ puts on token $j$ is $\exp(\beta \langle x_i(t), x_j(t) \rangle) / Z_i(t)$, a softmax over the inner products, so the flow moves each token towards a convex combination of all tokens, weighted by their similarity to it.
- The source states that all of the results it shows are essentially the same for the unnormalized flow. For several of the clustering theorems it states more: the same result also holds for the full flow (2.3) with arbitrary query and key matrices and the value matrix the identity, or with the natural analogue of the unnormalized flow. The flow above is the case in which all three parameter matrices are the identity.
