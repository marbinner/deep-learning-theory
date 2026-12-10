---
type: definition
kind: object
summary: The triangle wave on the unit interval and its compositions, which rise and fall exponentially many times as the number of compositions grows.
source: "[[telgarsky2016benefits]]"
locator: "Lemma 17, and Lemma 16"
review: draft
axis: target
---

Let $\varphi$ be the ReLU, the positive part of its argument. The **triangle wave** is the map $h : [0,1] \to [0,1]$,

$$h(z) = \min\bigl\{\varphi(2z),\; \varphi(2 - 2z)\bigr\},$$

which rises linearly from $0$ at $z = 0$ to $1$ at $z = 1/2$ and falls linearly back to $0$ at $z = 1$. Its $k$-fold composition $h^{\circ k}$ is the **sawtooth function** of depth $k$: it has $2^{k-1}$ identical triangular teeth on $[0,1]$, each of height one and base $2^{1-k}$.

```quote
Set $f(z):=\sigma_{\textsc{r}}(2\sigma_{\textsc{r}}(z)-4\sigma_{\textsc{r}}(z-1/2))\in\mathcal{N}_{1}(2,1,1,1,1)$ (cf. Lemma 16).
Let real $z\in[0,1]$ and positive integer $k$ be given,
and choose the unique nonnegative integer $i_{k}\in\{0,\ldots,2^{k-1}\}$ and real $z_{k}\in[0,1)$
so that $z=(i_{k}+z_{k})2^{1-k}$.
Then

$$f^{k}(z)=\begin{cases}2z_{k}&\textup{when \(0\leq z_{k}\leq 1/2\)},\\
2(1-z_{k})&\textup{when \(1/2<z_{k}<1\)}.\end{cases}$$
```

> [!notation]
> - $h$ — the triangle wave on $[0,1]$, whose $k$-fold composition is the sawtooth function.
> - $z$ — a real number.

## Remarks

- The source calls it a triangle function and writes `\sigma_{\textsc{r}}` for the ReLU. Its Lemma 16 gives the form $\min\{\varphi(2z), \varphi(2-2z)\}$ of the wave, and lists $4z(1-z)$ as a third $(1,[0,1])$-triangle function, a parabola and not this piecewise-linear wave; its Corollary 15 counts the pieces on which $h^{\circ k}$ rises and falls. The form that its Lemma 17 composes, $\varphi(2\varphi(z)-4\varphi(z-1/2))$, agrees with $\min\{\varphi(2z), \varphi(2-2z)\}$ on $[0,1]$.
- The sawtooth is the target of the depth separation of [[telgarsky2016benefits]]: the target there is $x \mapsto h^{\circ(k^3+4)}(x_1)$ on the cube, so it depends on one coordinate only and is constant along the others.
- The Lipschitz constant of $h^{\circ k}$ is $2^{k}$, so a sawtooth of large depth oscillates fast as well as often. A target that oscillates many times on a fixed interval must have a large Lipschitz constant, and this is where the strength of the separation lies.
