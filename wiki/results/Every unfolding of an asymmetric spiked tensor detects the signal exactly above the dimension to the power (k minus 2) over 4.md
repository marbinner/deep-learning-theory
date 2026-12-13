---
type: result
summary: "In the asymmetric spiked tensor model of order k, the top singular vector of any unfolding correlates with the signal when the signal-to-noise ratio exceeds d^((k-2)/4), and its overlap tends to zero below that."
rigor: proved
kind: theorem
provenance: published
source: "[[benarous2021long]]"
locator: "Theorem 3.2"
models: ["[[Tensor PCA]]"]
assumes: ["[[Asymmetric spiked tensor with independent noise entries]]", "[[Tensor unfolding]]", "[[Dimension tending to infinity]]"]
independent-of: [target, architecture, initialization, objective]
supports: ["[[Tensor unfolding succeeds exactly above the dimension to the power (k minus 2) over 4]]"]
review: draft
---

Let $T = \beta\, v_1 \otimes \cdots \otimes v_k + Z$ be a tensor of order $k$ in dimension $d$ that satisfies [[Asymmetric spiked tensor with independent noise entries]]. Choose a set $\mathcal{I}$ of $q \leq k/2$ of its axes, and unfold $T$ along them, as in [[Tensor unfolding]], into a $d^q \times d^{k-q}$ matrix. Let $\hat v$ be the left singular vector of its largest singular value, and $v_{\mathcal{I}}$ the vectorization of the outer product of the $v_j$ with $j \in \mathcal{I}$, a unit vector of $\mathbb{R}^{d^q}$. Write the signal-to-noise ratio as

$$\beta = \varrho\, d^{(k-2)/4} .$$

Fix small $\mathfrak{c} > 0$ and $\delta > 0$. With high probability, for $d$ large enough:

- if $\varrho \geq 1 + d^{-(1/3 - \mathfrak{c})q}$, the largest singular value is an outlier of the spectrum, and
$$\lvert \langle \hat v, v_{\mathcal{I}} \rangle \rvert = \Bigl(1 + O\bigl(d^{\delta - q/2} (\varrho - 1)^{-3/2}\bigr)\Bigr) \sqrt{\frac{\varrho^4 - 1}{\varrho^4 + \varrho^2 d^{-(k-2q)/2}}} ;$$
- if $\varrho \leq 1 + d^{-(1/3 - \mathfrak{c})q}$, there is no outlier, and $\lvert \langle \hat v, v_{\mathcal{I}} \rangle \rvert \leq d^{4q\mathfrak{c}} \min\bigl\{ d^{-q/6},\, d^{-q/2} (\varrho - 1)^{-1} \bigr\}$, which tends to zero for $\mathfrak{c} < 1/24$.

The overlap is thus bounded away from zero when $\varrho > 1$ is fixed, tends to one as $\varrho$ grows, and tends to zero when $\varrho \leq 1$. The threshold $\beta = d^{(k-2)/4}$ is the same for every number $q$ and every choice of the axes.

```quote
Let $\beta=\lambda n^{(k-2)/4}$ with $\lambda\geqslant 0$ , fix arbitrarily small ${\mathfrak{c}}>0$ , and denote $\hat{s}_{1}$ the largest singular value of $\widetilde{\mathsf{Mat}_{\mathbb{I}}}(\bm{X})$ , and $\hat{\bm{v}}_{1}$ the corresponding left singular vector. For arbitrarily small $\delta>0$ , if $\lambda\geqslant 1+n^{-(1/3-{\mathfrak{c}})q}$ , with high probability, the largest singular value $\hat{s}_{1}$ is an outlier
```

> [!notation]
> - $T$ — the observed tensor.
> - $\beta$ — the signal-to-noise ratio.
> - $v$ — with an index from $1$ to $k$, the unit vector of one axis; their outer product is the signal. With the index $\mathcal{I}$, the vectorization of the outer product of the signal vectors of the axes in $\mathcal{I}$.
> - $Z$ — the noise tensor, with independent entries.
> - $\mathcal{I}$ — the set of axes along which the tensor is unfolded, which become the rows of the matrix.
> - $q$ — the number of axes in $\mathcal{I}$, at most $k/2$.
> - $\hat v$ — the left singular vector of the largest singular value of the unfolding, a unit vector of $\mathbb{R}^{d^q}$.
> - $\varrho$ — the signal-to-noise ratio in units of $d^{(k-2)/4}$; the source writes it `\lambda`.
> - $\mathfrak{c}$, $\delta$ — small positive numbers fixed before the dimension grows, which set the width of the window around the threshold and the size of the error.
> - $\varepsilon$ — a small positive number: the margin above the threshold in the theorem of Montanari and Richard.
> - $u_{\mathcal{I}}$ — the vectorization of the outer product of the signal vectors of the axes not in $\mathcal{I}$.

## Proof

The source proves it in Section 3 from its results on long random matrices (Theorems 2.3 and 2.4, proved in Section 4). Divided by $d^{(q-1)/2}$, the unfolding is the rank-one matrix $\beta d^{-(q-1)/2}\, v_{\mathcal{I}} u_{\mathcal{I}}^\top$ plus a $d^q \times d^{k-q}$ matrix with independent entries of variance $d^{-q}$. Here $u_{\mathcal{I}}$ is the vectorization of the outer product of the other signal vectors. The ratio of the sides of the matrix is $d^{k-2q}$, whose square root is $d^{(k-2q)/2}$. The matrix theorems put the threshold where the strength of the signal equals the square root of that, $d^{(k-2q)/4}$, and $\beta d^{-(q-1)/2} = d^{(k-2q)/4}$ exactly when $\beta = d^{(k-2)/4}$, whatever $q$.

## Remarks

- This is the conjecture [[Tensor unfolding succeeds exactly above the dimension to the power (k minus 2) over 4]], proved for the asymmetric noise. The conjecture is stated for the [[Spiked tensor model]], whose noise is symmetrized, and its signal is one vector repeated along all the axes. The source treats the asymmetric noise, with signal vectors that may differ along the axes, and does not treat the symmetric model. The source says that its threshold "matches the conjectured threshold".
- The theorem covers odd orders. Under asymmetric noise, [[montanari2014statistical]] proved success above the threshold only for even $k \geq 4$: a two-step recursive unfolding has loss tending to zero once $\beta \geq (1+\varepsilon)\, d^{(k-2)/4}$ (Theorem 5 there). Their proved bound for the symmetric model, [[Tensor unfolding recovers the spike above a polynomial signal-to-noise ratio]], is larger by a factor $d^{1/4}$ when $k$ is odd.
- In the sense of the conjecture, unfolding succeeds when the loss of its estimate tends to zero. For the singular vector of one unfolding, the theorem says this: it succeeds when $\beta / d^{(k-2)/4} \to \infty$, keeps an overlap $\sqrt{1 - \varrho^{-4}}$ at a fixed $\varrho > 1$ (to leading order, for $q < k/2$), and fails when $\varrho \leq 1$. A second step, such as the recursive unfolding of [[montanari2014statistical]], can bring the loss to zero at a fixed $\varrho > 1$.
- For $q \geq 2$ the singular vector estimates the vectorized outer product of several signal vectors, not a single one. The source's Algorithm 1 unfolds along one axis at a time, $q = 1$, and estimates each $v_i$ and $\beta$ above the same threshold (Theorem 3.3 of [[benarous2021long]]).
