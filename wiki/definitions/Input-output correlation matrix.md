---
type: definition
kind: quantity
summary: The average outer product of the labels and the inputs of a training set, whose singular modes a deep linear network learns.
source: "[[saxe2013exact]]"
locator: "Section 1.1, Eq. (3)"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

For the training data of a [[deep linear network (definition)|deep linear network]], with inputs $x_1, \dots, x_n \in \mathbb{R}^d$ and labels $y_1, \dots, y_n \in \mathbb{R}^c$, the **input-output correlation matrix** is

$$C = \frac{1}{n} \sum_{i=1}^{n} y_i x_i^\top \in \mathbb{R}^{c \times d} .$$

Its singular value decomposition is

$$C = \sum_{\alpha=1}^{r} s_\alpha u_\alpha v_\alpha^\top ,$$

with $s_1 \ge s_2 \ge \cdots \ge s_r > 0$ the singular values, $u_\alpha \in \mathbb{R}^c$ the output singular vectors, $v_\alpha \in \mathbb{R}^d$ the input singular vectors and $r = \operatorname{rank}(C)$.

```quote
Because we have assumed orthogonal input representations ($\Sigma^{11}=I$), the input-output correlation matrix contains all of the information about the dataset used in learning, and it plays a pivotal role in the learning dynamics. We consider its singular value decomposition (SVD) [...] which will be central in our analysis. Here ${V^{11}}$ is an $N_{1}\times N_{1}$ orthogonal matrix whose columns contain input-analyzing singular vectors $v_{\alpha}$ that reflect independent modes of variation in the input, ${U^{33}}$ is an $N_{3}\times N_{3}$ orthogonal matrix whose columns contain output-analyzing singular vectors $u_{\alpha}$ that reflect independent modes of variation in the output, and ${S^{31}}$ is an $N_{3}\times N_{1}$ matrix whose only nonzero elements are on the diagonal; these elements are the singular values $s_{\alpha},\alpha=1,\ldots,N_{1}$ ordered so that $s_{1}\geq s_{2}\geq\cdots\geq s_{N_{1}}$.
```

> [!notation]
> - $C$ — the input-output correlation matrix.
> - $\alpha$ — the index of a singular mode, from $1$ to $r$.
> - $r$ — the rank of $C$: the number of its non-zero singular values.
> - $s_\alpha$ — the singular value of mode $\alpha$, ordered from the largest.
> - $u_\alpha$ — the output singular vector of mode $\alpha$.
> - $v_\alpha$ — the input singular vector of mode $\alpha$.

## Remarks

- The sources write `\Sigma^{31}` for the unnormalised sum of the outer products of the labels and the inputs, which is $n$ times this matrix; this note normalises, so the mode strengths $s_\alpha$ in the results below are the source's strengths divided by $n$, which rescales the time unit of the dynamics and changes no comparison between modes. [[saxe2013exact]] writes `\Sigma^{11}` for the corresponding sum of the inputs with themselves and takes that sum to be the identity for whitened inputs.
- The matrix is the empirical cross-covariance of inputs and labels. Its singular values are the strengths of the independent input-output associations in the training set, and its singular vectors pair each input direction with the output direction it predicts.
