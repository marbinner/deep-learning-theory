---
type: definition
kind: procedure
summary: "Alternating exact optimization of the discriminator and the generator in a two-player game, each to a best response to the other's current parameters."
axis: algorithm
source: "[[arora2017generalization]]"
locator: "Appendix C, Algorithm 1"
review: draft
---

**Best-response training** runs a two-player game by alternating exact optimizations rather than following gradients. For generator parameters $v$ and discriminator parameters $u$ with objective $\mathcal{L}(v,u)$,

$$u_t = \arg\max_u \mathcal{L}(v_{t-1}, u), \qquad v_t = \arg\min_v \mathcal{L}(v, u_t).$$

The procedure is said to converge if both parameter sequences $(v_t)$ and $(u_t)$ converge.

> [!notation]
> - $v$ — the generator's parameters; the source writes them $\theta$, and they are updated at each step to maximize the discriminator's score (equivalently, to minimize its negative).
> - $u$ — the discriminator's parameters; the source writes them $\varphi$, and they are updated at each step to maximize the game objective.

```quote
We will analyze the “best response” procedure (as in Algorithm 1). We say the procedure converges if $\lim_{i\to\infty}\phi^{i}$ and $\lim_{i\to\infty}\theta^{i}$ exist.

Initialize $\theta^{0}$.

for $i=1$ to $T$ do

Let $\phi^{i}=\arg\max_{\phi}\E_{\tau\sim\mathcal{D}_{true}}[D_{\phi}(\tau)]-\E_{\tau\sim G(\theta)}[D_{\phi}(\tau)].$

Let $\theta^{i}=\arg\min_{\theta}-\E_{\tau\sim G(\theta)}[D_{\phi}(\tau)].$

end for

Algorithm 1 Best Response
```

## Remarks

- The source writes the generator parameter as $\theta$ and the discriminator parameter as $\varphi$; this wiki uses $\theta$ for all trainable parameters together, so this note writes them $v$ and $u$, as in [[Simultaneous gradient descent]].
- Unlike [[Simultaneous gradient descent]], each player sees the other's latest update before moving; in exchange, each optimization is exact. The source's Appendix C asks whether even this stronger procedure converges, and answers no on its three-point example.
- The source states the two optimizations for the objective with a measuring function in its Equation (2); the note writes the objective generically as $\mathcal{L}(v,u)$.
