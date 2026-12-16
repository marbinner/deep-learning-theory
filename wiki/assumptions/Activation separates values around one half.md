---
type: assumption
summary: There is a threshold c such that the activation sends every value above one half above c and every value below one half below c.
axis: architecture
source: "[[edelman2022inductive]]"
locator: "Appendix A.3"
review: draft
---

The activation $\varphi:\mathbb{R}\to\mathbb{R}$ separates values above and below one half: there is a constant $c\in\mathbb{R}$ such that

$$\varphi(u)>c\quad\text{for }u>\tfrac12,\qquad\varphi(v)<c\quad\text{for }v<\tfrac12.$$

```quote
Let $\sigma:\mathbb{R}\to\mathbb{R}$ be any activation function that satisfies the following condition: there is a constant $c\in\mathbb{R}$ such that for $a>\frac{1}{2}$ and $b<\frac{1}{2}$, we have $\sigma(a)>c$, $\sigma(b)<c$.
```

> [!notation]
> - $c$ — the threshold that separates the activation values on the two sides of one half.
> - $u$, $v$ — two real arguments of the activation.

## Remarks

- The source writes the activation as `\sigma`; this note writes $\varphi$. The condition is the one the source states at the start of the proof of Proposition 4.4 in Appendix A.3.
- The condition is not implied by [[Activation is Lipschitz and vanishes at zero]]: the zero activation is Lipschitz, vanishes at zero, and does not separate any values. Nor does it require continuity or Lipschitzness; it only asks that the activation take values on opposite sides of $c$ at inputs on opposite sides of one half.
