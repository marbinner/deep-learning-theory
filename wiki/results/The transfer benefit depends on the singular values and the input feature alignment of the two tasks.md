---
type: result
summary: In the analytic theory of two tasks learned by one deep linear network, the transfer benefit depends on the singular values of both teachers and on the alignment of their input feature subspaces, not on their output directions.
rigor: heuristic
provenance: published
source: "[[lampinen2019analytic]]"
locator: "Section 4 and Appendix D, Thm 1"
assumes: ["[[Whitened inputs]]", "[[Low-rank linear teacher with additive noise]]", "[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Training-aligned initialization]]", "[[Large input and output dimension at a fixed aspect ratio]]"]
quantity: ["[[Transfer benefit]]"]
models: ["[[Deep linear network]]"]
about: ["[[Representation learning for transfer]]"]
review: draft
---

Consider two tasks, $j$ and $j'$, whose labels come from [[Low-rank linear teacher with additive noise|linear teachers of low finite rank]] with independent Gaussian noise, on the same [[Whitened inputs|whitened inputs]], and a [[Deep linear network (definition)|deep linear network]] with one head for each task, which shares its input layer between them, is [[Training-aligned initialization|training-aligned]], and is trained by [[Gradient flow (definition)|gradient flow]] on the [[squared loss]] in the [[Large input and output dimension at a fixed aspect ratio|limit of large input and output dimension]].

Let $v^\star_j$ and $v^\star_{j'}$ be the matrices whose columns are the input singular vectors of the two teachers, let $u^\star_j$ and $u^\star_{j'}$ be the matrices of their output singular vectors, and let

$$Q = v^{\star\top}_j v^\star_{j'}$$

be the matrix of overlaps of their input feature subspaces. Then the [[Transfer benefit]] of task $j'$ on task $j$ is unaffected by $u^\star_j$ and $u^\star_{j'}$, and is determined only by the variance of the noise, the singular values of the two teachers and $Q$.

```quote
In App. D we show that the transfer benefit depends on both [...] only through ${\bf\overline{S}}^{A}$, ${\bf\overline{S}}^{B}$, and the $\overline{N}^{A}_{2}$ by $\overline{N}^{B}_{2}$ similarity matrix ${\bf\overline{Q}}={{\bf\overline{V}}^{A}}^{T}{\bf\overline{V}}^{B}$. If we think of the columns of each [...] as spanning a low dimensional feature space in [...] dimensional input space that is important for each task, then [...] reflects the input feature subspace similarity matrix. Interestingly, the transfer benefit is independent of output singular vectors [...] What matters for knowledge transfer in this setting are the relevant input features, not how you must respond to them.
```

> [!notation]
> - $v^\star_j$ — the matrix of input singular vectors of the teacher of task $j$.
> - $u^\star_j$ — the matrix of output singular vectors of the teacher of task $j$.
> - $Q$ — the matrix of overlaps of the input feature subspaces of the two tasks.

## Derivation

The test error of a student on a task is written in terms of the singular modes of the student and of the teacher, and the output singular vectors of the teacher enter it only through their inner products with the student's output singular vectors (Eq. (7) of the source). The two heads of the composite student are trained on the same inputs and share their input layer, so their input singular vectors are shared (Section 4). From these the source derives, in Appendix D, that the transfer benefit is fixed by the noise variance, the two sets of teacher singular values and $Q$.

## Remarks

- The source names the two tasks A and B and writes the input singular vectors as `\overline{V}`, the output singular vectors as `\overline{U}`, the singular values as `\overline{S}` and the number of hidden units of a teacher as `\overline{N}_2`. This note writes $j$ and $j'$, $v^\star$, $u^\star$, and the singular values without a symbol.
- What the result does not say is how large the benefit is. The source plots the benefit for two rank-one teachers as a function of their two singular values and their alignment (Figure 5), and reports that knowledge passes from a task of high signal-to-noise ratio to one of low ratio, that the benefit grows with alignment, and that a task of high ratio needs a well aligned partner for the transfer to be positive (Section 4).
- The source assumes batch gradient descent with a small learning rate, which it approximates by the differential equation of gradient flow (Section 3.1).
- The result is a property of the analytic theory, which is derived for training-aligned students in the limit of large input and output dimension. The source reports that randomly initialized students reach nearly the same optimal test risk, with a lag in the stopping time (Section 3.4).
