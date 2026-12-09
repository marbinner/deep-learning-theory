---
type: result
summary: In a deep linear network the test error falls while the modes of the data are learned and rises once the student fits the noise, so early stopping is optimal.
rigor: heuristic
provenance: published
source: "[[lampinen2019analytic]]"
locator: "Section 3.3, Eq. (15), with Eqs. (9), (11) and (12)"
assumes: ["[[Whitened inputs]]"]
uses: ["[[Training-aligned initialization]]", "[[Input-output correlation matrix]]", "[[Connectivity mode]]", "[[Singular modes of a deep linear network are learned in order of decreasing singular value]]"]
frameworks: ["[[Random matrix theory]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a teacher map $W^\star \in \mathbb{R}^{c \times d}$ have $r$ non-zero singular values $s^\star_1 \ge \cdots \ge s^\star_r > 0$ with singular vectors $u^\star_\alpha$ and $v^\star_\alpha$. Let the labels of $n = d$ whitened inputs be $y_i = W^\star x_i + z_i$, where the entries of the noise $z_i$ are independent with mean zero and variance $1$, so that the teacher's singular values are signal-to-noise ratios. Let a three-layer deep linear network with $r \le m \le \min(c,d)$ hidden units, [[whitened inputs]] and a [[training-aligned initialization]] of strength $\rho_0$ be trained by gradient flow on the squared error.

In the limit $d, c \to \infty$ with $c/d \to \mathcal{A} \in (0,1]$ and $r$ fixed, the expected test error on a fresh input, divided by the mean squared norm of the teacher's output, is

$$R(t) = \frac{1}{\sum_{\alpha=1}^{r} (s^\star_\alpha)^2} \Bigl[ (m-r) \bigl\langle \rho(t;s)^2 \bigr\rangle + \sum_{\alpha=1}^{r} \Bigl( \bigl(\rho_\alpha(t) - s^\star_\alpha\bigr)^2 + 2 \rho_\alpha(t) s^\star_\alpha \bigl(1 - \omega(s^\star_\alpha)\bigr) \Bigr) \Bigr] ,$$

where $\rho_\alpha(t) = \rho(t;s_\alpha)$ is the strength at time $t$ of a mode whose singular value in the training data is $s_\alpha$, the average $\langle \cdot \rangle$ is over the singular values of the training data that the student fits and that carry no teacher signal, and the singular values and singular vectors of the training data are related to the teacher's by

$$s_\alpha = \begin{cases} \dfrac{1}{s^\star_\alpha} \sqrt{\bigl(1 + (s^\star_\alpha)^2\bigr)\bigl(\mathcal{A} + (s^\star_\alpha)^2\bigr)} & \text{for } s^\star_\alpha > \mathcal{A}^{1/4} , \\[2ex] 1 + \sqrt{\mathcal{A}} & \text{for } s^\star_\alpha \le \mathcal{A}^{1/4} , \end{cases}$$

$$\omega(s^\star) = \begin{cases} \Bigl[ 1 - \dfrac{\mathcal{A}\bigl(1 + (s^\star)^2\bigr)}{(s^\star)^2\bigl(\mathcal{A} + (s^\star)^2\bigr)} \Bigr]^{1/2} \Bigl[ 1 - \dfrac{\mathcal{A} + (s^\star)^2}{(s^\star)^2\bigl(1 + (s^\star)^2\bigr)} \Bigr]^{1/2} & \text{for } s^\star > \mathcal{A}^{1/4} , \\[2ex] 0 & \text{for } s^\star \le \mathcal{A}^{1/4} . \end{cases}$$

The first term grows with time, and each term of the sum is smallest at $\rho_\alpha(t) = s^\star_\alpha \omega(s^\star_\alpha)$, which is below $s^\star_\alpha$. Hence the test error falls while the mode strengths approach $s^\star_\alpha \omega(s^\star_\alpha)$ and rises afterwards, as the strengths grow towards the values of the training data and the student fits the noise; its minimum over training time is reached at an intermediate time.

> [!notation]
> - $\mathcal{A}$ — the aspect ratio of the output to the input dimension, $c/d$.
> - $\omega$ — the overlap between the singular vectors of the training data and those of the teacher, the product of the two inner products, for a mode of the given teacher singular value.
> - $z_i$ — the noise vector added to label $i$.

## Derivation

The learning curve $\rho(t;s)$ is the exact solution of [[Singular modes of a deep linear network are learned in order of decreasing singular value]] for a training-aligned student, with $s$ the singular value of the mode in the training data. The training data is the teacher's map plus noise, so its singular values and vectors are those of a low-rank matrix with a large random perturbation; in the limit above they are given by the two display equations, which come from random matrix theory: a teacher mode is visible in the data only if its signal-to-noise ratio exceeds $\mathcal{A}^{1/4}$, and the singular values of the noise are spread over the interval between $1 - \sqrt{\mathcal{A}}$ and $1 + \sqrt{\mathcal{A}}$, the [[Marchenko-Pastur law]]. The test error then splits into one term for each teacher mode, whose error $( \rho - s^\star )^2 + 2\rho s^\star (1 - \omega)$ falls as the strength approaches $s^\star \omega$ and rises after, and one term for the modes the student fits from the noise.

## Remarks

- The statement is asymptotic in the sizes and assumes a student whose singular vectors are already those of the training data. The source reports that a randomly initialized student reaches the same minimal test error with a lag in the training time, and that the lag is longer for deeper students.
- The source also derives the training error along the same trajectory, and shows that it keeps falling while the test error rises, so the gap between them widens after the optimal stopping time.
- The source uses the theory to explain why labels that are randomized conserve their mean and variance but are learned more slowly than structured labels: randomizing spreads the signal over all directions and removes the outlier singular values that a wave of learning reaches first.
- The interval of noise singular values and the exponent $1/4$ assume unit noise variance, which is a choice of scale and not a restriction.
