---
type: result
summary: In a deep linear network the test error falls while the modes of the data are learned and rises once the student fits the noise, so the training error is least at an intermediate stopping time.
rigor: heuristic
provenance: published
source: "[[lampinen2019analytic]]"
locator: "Section 3.3, Eq. (15), with Eqs. (9), (11) and (12)"
assumes: ["[[Whitened inputs]]", "[[Low-rank linear teacher with additive noise]]", "[[Large input and output dimension at a fixed aspect ratio]]"]
uses: ["[[Training-aligned initialization]]", "[[Input-output correlation matrix]]", "[[Connectivity mode]]", "[[Singular modes of a deep linear network are learned in order of decreasing singular value]]"]
frameworks: ["[[Random matrix theory]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a teacher map $W^\star \in \mathbb{R}^{c \times d}$ have $r$ non-zero singular values $s^\star_1 \ge \cdots \ge s^\star_r > 0$ with singular vectors $u^\star_\alpha$ and $v^\star_\alpha$. Let the labels of $n = d$ whitened inputs be $y_i = W^\star x_i + z_i$, where the entries of the noise $z_i$ are independent Gaussian with mean zero and variance $1/d$, the variance parameter of the source being set to one so that the teacher's singular values are signal-to-noise ratios. Let a three-layer deep linear network whose input and output layers match the teacher's, with $m \ge r$ hidden units, [[whitened inputs]] and a [[training-aligned initialization]] of strength $\rho_0$ be trained on the squared error by batch gradient descent at a small learning rate, which the source writes as the gradient flow of its Equation (8).

In the limit $d, c \to \infty$ with $c/d \to \mathcal{A} \in (0,1]$ and $r$ fixed, the expected test error on a fresh input, divided by the mean squared norm of the teacher's output, is

$$R(t) = \frac{1}{\sum_{\alpha=1}^{r} (s^\star_\alpha)^2} \Bigl[ (m-r) \bigl\langle \rho(t;s)^2 \bigr\rangle + \sum_{\alpha=1}^{r} \Bigl( \bigl(\rho_\alpha(t) - s^\star_\alpha\bigr)^2 + 2 \rho_\alpha(t) s^\star_\alpha \bigl(1 - \omega(s^\star_\alpha)\bigr) \Bigr) \Bigr] ,$$

where $\rho_\alpha(t) = \rho(t;s_\alpha)$ is the strength at time $t$ of a mode whose singular value in the training data is $s_\alpha$, the average $\langle \cdot \rangle$ is with respect to the [[Marchenko-Pastur law]] of the singular values of the training data, over the part of that distribution above the point at which a fraction $m/c$ of its mass lies to the right (the entire range for the full-rank student $m = c$), and the singular values and singular vectors of the training data are related to the teacher's by

$$s_\alpha = \begin{cases} \dfrac{1}{s^\star_\alpha} \sqrt{\bigl(1 + (s^\star_\alpha)^2\bigr)\bigl(\mathcal{A} + (s^\star_\alpha)^2\bigr)} & \text{for } s^\star_\alpha > \mathcal{A}^{1/4} , \\[2ex] 1 + \sqrt{\mathcal{A}} & \text{for } s^\star_\alpha \le \mathcal{A}^{1/4} , \end{cases}$$

$$\omega(s^\star) = \begin{cases} \Bigl[ 1 - \dfrac{\mathcal{A}\bigl(1 + (s^\star)^2\bigr)}{(s^\star)^2\bigl(\mathcal{A} + (s^\star)^2\bigr)} \Bigr]^{1/2} \Bigl[ 1 - \dfrac{\mathcal{A} + (s^\star)^2}{(s^\star)^2\bigl(1 + (s^\star)^2\bigr)} \Bigr]^{1/2} & \text{for } s^\star > \mathcal{A}^{1/4} , \\[2ex] 0 & \text{for } s^\star \le \mathcal{A}^{1/4} . \end{cases}$$

```quote
Inserting the TA training dynamics in (10) into $\mathcal{\varepsilon}_{\text{test}}$ in (7), and using (11), (12) and (13) to relate training data to the teacher, we find [...] Together (14) and (15) constitute a complete theory of generalization dynamics in terms of the structure of the data distribution (i.e. the teacher rank $\overline{N}_{2}$, teacher SNRs $\{\overline{s}_{\alpha}\}$, and the teacher aspect ratio $\mathcal{A}=\overline{N}_{3}/\overline{N}_{1}$), the architectural complexity of the student (i.e. its rank $N_{2}$, its number of layers $N_{l}$, and the norm $\epsilon$ of its initialization), and the training time $t$. They yield considerable insight into the dynamics of good generalization early in learning and overfitting later, as we show below. [...] Initially, strong singular values associated with large SNR teacher modes are learned and both $\mathcal{\varepsilon}_{\text{train}}$ and $\mathcal{\varepsilon}_{\text{test}}$ drop. [...] However, as time progresses, the singular mode detection wave penetrates the MP sea, and the student picks up noise structure in the data, so $\mathcal{\varepsilon}_{\text{train}}$ drops but $\mathcal{\varepsilon}_{\text{test}}$ rises, indicating the onset of overfitting.
```

The source shows the minimization for a rank $1$ teacher whose signal-to-noise ratio is beyond the phase transition: there the optimal early stopping happens before the detection wave reaches the Marchenko-Pastur sea, so the source neglects the average term, and the term of the sum for the single mode is smallest at $\rho_1(t) = s^\star_1 \omega(s^\star_1)$, which is below $s^\star_1$, and the optimal test error is then $1 - \omega(s^\star_1)^2$. With higher rank teachers the source says the modes must negotiate a more complex trade-off between them. Along the trajectories the source derives, the training error drops at the times when the test error rises once the detection wave penetrates the noise, which the source reads as the onset of overfitting, and the test error reaches its minimum over training time at an intermediate time.

> [!notation]
> - $\mathcal{A}$ — the aspect ratio of the output to the input dimension, $c/d$.
> - $\omega$ — the overlap between the singular vectors of the training data and those of the teacher, the product of the two inner products, for a mode of the given teacher singular value.
> - $z_i$ — the noise vector added to label $i$.

## Derivation

The learning curve $\rho(t;s)$ is the exact solution of [[Singular modes of a deep linear network are learned in order of decreasing singular value]] for a training-aligned student, with $s$ the singular value of the mode in the training data. The training data is the teacher's map plus noise, so its singular values and vectors are those of a low-rank matrix with a large random perturbation; in the limit above they are given by the two display equations, which come from random matrix theory: a teacher mode is visible in the data only if its signal-to-noise ratio exceeds $\mathcal{A}^{1/4}$, and the singular values of the noise are spread over the interval between $1 - \sqrt{\mathcal{A}}$ and $1 + \sqrt{\mathcal{A}}$, the [[Marchenko-Pastur law]]. The test error then splits into one term for each teacher mode, whose error $( \rho - s^\star )^2 + 2\rho s^\star (1 - \omega)$ falls as the strength approaches $s^\star \omega$ and rises after, and one term for the modes the student fits from the noise. For the rank $1$ teacher beyond the phase transition the source minimizes Eq. (15) by neglecting the average term, which holds before the detection wave reaches the Marchenko-Pastur sea, and reads the optimum as the minimum of the single mode term; the minimum of that term follows from the derivative of $(s^\star - \rho)^2 + 2\rho s^\star (1-\omega)$ in $\rho$, which vanishes at $\rho = s^\star \omega$ with value $1 - \omega^2$.

## Remarks

- The statement is asymptotic in the sizes and assumes a student whose singular vectors are already those of the training data. The source reports that a randomly initialized student reaches the same minimal test error with a lag in the training time, and that the lag is longer for deeper students.
- The source also derives the training error along the same trajectory: at the times when the detection wave penetrates the noise its training error drops while its test error rises, which the source reads as the onset of overfitting.
- The source uses the theory to explain why labels that are randomized conserve their mean and variance but are learned more slowly than structured labels: randomizing spreads the signal over all directions and removes the outlier singular values that a wave of learning reaches first.
- The source sets the noise variance parameter $\sigma_z$ to one, so that the teacher's singular values are the signal-to-noise ratios.
