---
type: definition
kind: quantity
summary: "A measure of how much a function on the states of a Markov decision process varies between states connected by transitions, weighted by the transition probabilities."
source: "[[chandrasekar2026laplacian]]"
locator: "Appendix B.1.1, Definition B.2 and Equation (9)"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

Let $M$ be a [[Discounted Markov decision process]] with state transition kernel $P$, let $g_0$ be a policy with state transition probabilities

$$P_{g_0}(s,s')=\sum_{a\in\mathcal{A}}g_0(a\mid s)P(s'\mid s,a),$$

and let $h:\mathcal{S}\to\mathbb{R}$ be a function on states. The **graph total variation** of $h$ is

$$\lVert h\rVert_G=\left[\frac{1}{2}\sum_{(s,s')\in\mathcal{S}\times\mathcal{S}}P_{g_0}(s,s')\bigl(h(s)-h(s')\bigr)^2\right]^{1/2}.$$

```quote
#### Definition B.2 (Graph Total Variation) .

For any graph signal $f:\mathscr{V}\to\mathbb{R}$, the graph total variation is defined as

$$\|f\|_{G}\,\dot{=}\,\left[\frac{1}{2}\sum_{(i,j)\in\mathscr{E}}w_{ij}(f(i)-f(j))^{2}\right]^{\frac{1}{2}}.$$

(9)

The graph total variation captures the differences between signal values at connected vertices, weighted by their edge strengths. Smaller values of $\|f\|_{G}$ indicate that the signal varies smoothly across connected vertices. The factor $\frac{1}{2}$ accounts for double-counting in undirected graphs; Zhu and Rabbat [2012] omit this term by enumerating each edge exactly once.
```

> [!notation]
> - $g_0$ — the policy whose transition probabilities weight the states.
> - $P_{g_0}$ — the transition probabilities between states induced by $g_0$.
> - $h$ — the function on states whose variation is measured.
> - $G$ — the subscript of the graph total variation norm.

## Remarks

- The source writes the graph as `G=(V,E)` with edge weights `w_{ij}` and the signal as `f`; this note writes the state space $\mathcal{S}$ and the signal as $h$. The source also uses Eqn. (1) for the graph total variation of a function over states under a fixed policy `\pi`, with the transition probabilities as weights.
