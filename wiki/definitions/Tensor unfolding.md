---
type: definition
kind: procedure
summary: "Arranging the entries of a tensor into a matrix and taking its leading singular vector, the polynomial-time estimator of the planted vector of a spiked tensor model."
axis: algorithm
source: "[[montanari2014statistical]]"
models: ["[[Tensor PCA]]"]
locator: "Eq. (20), Section 3.1"
review: draft
---

**Tensor unfolding** is the procedure that rearranges the entries of a $k$-th order tensor into a matrix, its **matricization**, and reads the planted vector from the leading singular vectors of that matrix. For a [[Spiked tensor model|spiked tensor]] $T$ and $0 \le q \le k$, the matricization $\operatorname{Mat}_q(T)$ is the $d^q \times d^{k-q}$ matrix whose row index runs over the first $q$ indices of $T$ and whose column index runs over the remaining $k-q$, each in lexicographic order. The estimator takes the top right singular vector of $\operatorname{Mat}_q(T)$ with $q = \lceil k/2 \rceil$, the choice that makes the matrix as square as possible; that vector has length $d^{\lfloor k/2 \rfloor}$ and estimates the vectorization of $(v^\star)^{\otimes\lfloor k/2\rfloor}$, which is $v^\star$ itself when $k = 3$. The source's recursive unfolding takes a second matricization of that vector and its leading singular vector to obtain an estimate in $\mathbb{R}^d$ (Section 3.2).

```quote
For an integer $0\leq q\leq k$, we introduce the unfolding (also referred to as matricization or reshape) operator ${\sf Mat}_{q}:\otimes^{k}\mathbb{R}^{n}\to\mathbb{R}^{n^{q}\times n^{k-q}}$ as follows. For any indices $i_{1},i_{2},\cdots,i_{k}\in[n]$, we let $a=1+\sum_{j=1}^{q}(i_{j}-1)n^{j-1}$ and $b=1+\sum_{j=q+1}^{k}(i_{j}-1)n^{j-q-1}$, and define

$$\left[{\sf Mat}_{q}(\mathbf{X})\right]_{a,b}=\mathbf{X}_{i_{1},i_{2},\cdots,i_{k}}~~.~~$$
```

> [!notation]
> - $\operatorname{Mat}_q$ — the matricization of a $k$-th order tensor into a $d^q \times d^{k-q}$ matrix.
> - $q$ — the number of leading indices of the tensor that become the rows of its matricization.

## Remarks

- The source writes the dimension `n` and the tensor `X`; this note writes $d$ and $T$. The source's `Mat_q` is written here with an upright operator name.
- The procedure is polynomial time in the number of entries of $T$, which is $d^k$ for a fixed order $k$; that is what makes it a tractable estimator in the sense of the model.
- The source's Lemma 3.1 shows that the operator norm of the matricized noise is smallest, up to constants, when the matricization is as square as possible, which is why $q = \lceil k/2 \rceil$ is the choice analysed.
