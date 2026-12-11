---
type: definition
kind: object
summary: The minimax objective of a generative adversarial network, its value function, and the two objectives by which the generator is trained.
axis: objective
source: "[[goodfellow2014generative]]"
locator: "Eq. (1) and Section 3"
review: draft
---

The **generative adversarial game** of a [[Generative adversarial network (definition)|generative adversarial network]] is the two-player game with value function

$$V(g, D) = \mathbb{E}_{x \sim \mathcal{D}}\left[\log D(x)\right] + \mathbb{E}_{z}\left[\log\left(1 - D(g(z))\right)\right],$$

in which the discriminator maximizes $V$ and the generator minimizes it:

$$\min_{g} \max_{D} V(g, D).$$

Write $V^\star(g) = \max_D V(g, D)$ for the value at the optimal discriminator for a fixed generator. The generator has two objectives in use. The **original** one is $\log(1 - D(g(z)))$, the generator's term of $V$; it is what the minimax game above prescribes. The **non-saturating** one is $-\log D(g(z))$, which the source adopts in practice because the original objective's gradient is small early in training; it has the same fixed point, and the source says so.

> [!notation]
> - $V$ — the value function of the game, a function of the generator and the discriminator.
> - $V^\star$ — the value at the optimal discriminator, for a fixed generator.

```quote
In other words, $D$ and $G$ play the following two-player minimax game with value function $V(G,D)$:

$$\min_{G}\max_{D}V(D,G)=\mathbb{E}_{\bm{x}\sim p_{\text{data}}(\bm{x})}[\log D(\bm{x})]+\mathbb{E}_{\bm{z}\sim p_{\bm{z}}(\bm{z})}[\log(1-D(G(\bm{z})))].$$

[...]

In practice, equation 1 may not provide sufficient gradient for $G$ to learn well. Early in learning, when $G$ is poor, $D$ can reject samples with high confidence because they are clearly different from the training data. In this case, $\log(1-D(G(\bm{z})))$ saturates. Rather than training $G$ to minimize $\log(1-D(G(\bm{z})))$ we can train $G$ to maximize $\log D(G(\bm{z}))$. This objective function results in the same fixed point of the dynamics of $G$ and $D$ but provides much stronger gradients early in learning.
```

## Remarks

- The source writes the game as `min_G max_D V(D,G)` and calls the value at the optimal discriminator `C(G)`; this note writes $V(g,D)$ and $V^\star(g)$, because that letter is the number of classes elsewhere in the wiki.
- The two generator objectives are not the same function: the source introduces the non-saturating one in Section 3 and says that it results in the same fixed point but gives much stronger gradients early in learning. The difference is the subject of [[The non-saturating generator gradient is the reverse KL divergence minus twice the Jensen-Shannon divergence]].
- The expectations are over the data distribution and over the latent prior. On a finite sample they are replaced by averages over a minibatch, and the source alternates $k$ steps of the discriminator with one step of the generator (Algorithm 1).
