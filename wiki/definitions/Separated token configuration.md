---
type: definition
kind: property
summary: "A configuration of tokens lying in small spherical caps around separated centers, with a margin that stays positive as the inverse temperature grows."
axis: data
source: "[[geshkovski2024dynamic]]"
locator: "Definition 1.1"
review: draft
---

A configuration of $N$ tokens $x_1, \dots, x_N \in \mathbb{S}^{d-1}$, with $d, N \ge 2$, is **$(\beta, \varepsilon)$-separated** when $\beta > 1$, $\varepsilon \in (0, 1/16)$, and there are $k \le N$ centers $c_1, \dots, c_k \in \mathbb{S}^{d-1}$ such that:

- every token lies in one of the $k$ spherical caps of inner-product height $1-\varepsilon$,

$$C_q(\varepsilon) = \{ x \in \mathbb{S}^{d-1} : \langle x, c_q \rangle \ge 1 - \varepsilon \},$$

so $x_i \in \bigcup_{q=1}^{k} C_q(\varepsilon)$ for all $i \in [N]$;

- the margin

$$\gamma(\beta) := 1 - \alpha - 8\varepsilon - \frac{1}{\beta} \log\left(\frac{2N^{2}}{\varepsilon}\right)$$

is positive and of order $\Omega(1)$, where $\alpha$ is the largest inner product between points in two distinct expanded caps,

$$\alpha := \max_{\substack{i \neq j \in [k]\\ x \in C_i(2\varepsilon),\, y \in C_j(2\varepsilon)}} \langle x, y \rangle .$$

The source uses this condition on initial token configurations for its metastability theorem.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $\beta$ — the inverse temperature of the self-attention: the scale of the inner products in the softmax weights.
> - $\varepsilon$ — the cap-radius parameter, in $(0, 1/16)$.
> - $q$ — an index over the caps.
> - $c_q$ — the center of cap $q$.
> - $C_q(\varepsilon)$ — the spherical cap of points whose inner product with $c_q$ is at least $1-\varepsilon$.
> - $\alpha$ — the largest inner product between points in two different expanded caps $C_i(2\varepsilon)$ and $C_j(2\varepsilon)$.
> - $\gamma(\beta)$ — the separation margin defined in the note.

```quote
Suppose $d,n\geqslant 2$, $\beta>1$ and $\varepsilon\in(0,\frac{1}{16})$.
We call $(x_{i})_{i=1}^{n}\in(\mathbb{S}^{d-1})^{n}$ a $(\beta,\varepsilon)$-separated configuration if there exist $k\leqslant n$ points $w_{1},\ldots,w_{k}\in\mathbb{S}^{d-1}$ such that

- 1.

For all $i\in\{1,\ldots,n\}$,

$$x_{i}(0)\in\bigcup_{q=1}^{k}{S}_{q}(\varepsilon)$$

where ${S}_{q}(\varepsilon)$ is the spherical cap centered at $w_{q}$ of radius (or “height”) $1-\varepsilon$:

$${S}_{q}(\varepsilon):=\left\{x\in\mathbb{S}^{d-1}\colon\langle x,w_{q}\rangle\geqslant 1-\varepsilon\right\}.$$

(1.2)

- 2.

Furthermore,

$$\gamma(\beta):=1-\alpha-8\varepsilon-\frac{1}{\beta}\log\left(\frac{2n^{2}}{\varepsilon}\right)>0\hskip 14.22636pt\text{ and }\hskip 14.22636pt\gamma(\beta)=\Omega(1)$$

(1.3)

with

$$\alpha:=\underset{\begin{subarray}{c}(x,y)\in{S}_{i}(2\varepsilon)\times{S}_{j}(2\varepsilon)\\
i\neq j\in\{1,\ldots,k\}\end{subarray}}{\max}\langle x,y\rangle.$$

(1.4)
```

## Remarks

- The condition is on the data: it constrains the initial token configuration. It requires the $k$ groups to be separated by at least $1-\alpha$ in inner product, much larger than the cap radius $\varepsilon$ when $\beta$ is large.
- The source notes that when $d$ and $N$ are fixed and $\beta \to \infty$, condition $\gamma(\beta)>0$ is essentially a requirement that $\varepsilon$ be small compared with $1-\alpha$.
