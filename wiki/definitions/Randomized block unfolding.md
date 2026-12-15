---
type: definition
kind: procedure
summary: "A randomized modification of tensor unfolding for an order-three spiked tensor that rotates the coordinates, splits them into three parts, and combines the leading singular vectors of three restricted unfoldings."
axis: algorithm
source: "[[hopkins2015tensor]]"
models: ["[[Tensor PCA]]"]
locator: "Algorithm 5.14"
uses: ["[[Tensor unfolding]]"]
review: draft
---

**Randomized block unfolding** is an estimator of the planted vector of a three-way [[Spiked tensor model|spiked tensor]] that modifies [[Tensor unfolding]]. It chooses a random rotation of the coordinates and a random partition of the coordinates into three parts. It unfolds the rotated tensor as in [[Tensor unfolding]] with two axes as rows and one as columns, forms the restricted unfolding for each choice of one part as the rows and the other two parts as the columns, subtracts the scalar multiple of the identity from its Gram matrix that the source prescribes to center it, and computes the leading singular vector. It outputs the normalized sum of the three leading singular vectors, rotated back to the original coordinates (Algorithm 5.14 of [[hopkins2015tensor]]).

```quote
Take $X,Y,Z$ a random partition of $[n]$, and $R$ a random rotation of $\mathbb{R}^{n}$.
Let $P_{X}$, $P_{Y}$, and $P_{Z}$ be the diagonal projectors onto the coordinates indicated by $X$, $Y$, and $Z$.
Let ${\mathbf{U}}\mathrel{\mathop{:}}=R^{\otimes 3}\mathbf{T}$, so that we have the matrix unfolding $U\mathrel{\mathop{:}}=(R\otimes R)TR^{T}$
Using the matrix power method, compute the top singular vectors $v_{X}$, $v_{Y}$, and $v_{Z}$ respectively of the matrices

$\displaystyle M_{X}$
$\displaystyle\mathrel{\mathop{:}}=P_{X}U^{T}(P_{Y}\otimes P_{Z})UP_{X}-n^{2}/9\cdot\mathop{\mathrm{Id}}\!\mathinner{}$

$\displaystyle M_{Y}$
$\displaystyle\mathrel{\mathop{:}}=P_{Y}U^{T}(P_{Z}\otimes P_{X})UP_{Y}-n^{2}/9\cdot\mathop{\mathrm{Id}}\!\mathinner{}$

$\displaystyle M_{Z}$
$\displaystyle\mathrel{\mathop{:}}=P_{Z}U^{T}(P_{X}\otimes P_{Y})UP_{Z}-n^{2}/9\cdot\mathop{\mathrm{Id}}\!\mathinner{}\,.$

Output the normalization of $R^{-1}(v_{X}+v_{Y}+v_{Z})$.
```

## Remarks

- The source writes the dimension as `n`, the tensor as `\mathbf{T}`, and the rotation as `R`; this note writes $d$ and uses the symbols of [[Tensor unfolding]] and [[Spiked tensor model]].
- The source's input has symmetric Gaussian noise of unit variance (Problem 1.3), and its centering term `n^2/9` is the expected diagonal of the restricted Gram matrix under that normalization. The symmetric noise of the [[Spiked tensor model]] has variance $1/(2d)$ in the entries with distinct indices; applying the procedure to $\sqrt{2d}\,T$ gives the source's normalization, while applying it directly to $T$ requires scaling the centering term to $d/18$.
- The algorithm is randomized through the rotation and the partition. The source shows that each of the three restricted Gram matrices, after centering, is close to a rank-one matrix aligned with the restricted rotated signal (Theorem 5.17).
- It differs from the plain [[Tensor unfolding]] of [[montanari2014statistical]]: the source describes it as "not precisely identical" to that algorithm, but "based on tensor unfolding with only superficial modifications" (Section 5.5).
