---
type: result
summary: "Under gradient flow a quadratic network learns the directions of a power-law quadratic teacher one after another, and for weights that fall faster than the inverse square root of the rank the risk follows a power law in time."
rigor: proved
kind: theorem
provenance: published
source: "[[benarous2025learning]]"
locator: "Theorem 1 and Corollary 1, Section 3; Appendices D.3 and D.5"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Quadratic teacher with power-law weights over a number of directions that grows with the dimension]]", "[[Quadratic student with centred units and no output weights]]", "[[Gaussian weight vectors of about unit length]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Student width in proportion to a slowly decaying teacher and fixed for a fast decaying one]]"]
shows: ["[[Neural scaling laws]]"]
explains: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]"]
about: ["[[Neural scaling laws]]", "[[Theory of neural scaling laws]]", "[[Predicting scaling exponents from data]]", "[[Learning order from the data distribution]]"]
review: draft
---

Take [[Isotropic Gaussian covariates|isotropic Gaussian inputs]] and a [[Quadratic teacher with power-law weights over a number of directions that grows with the dimension|quadratic teacher]] with $P$ directions, where direction $k$ has the weight $k^{-\gamma}/Z$. Train a [[Quadratic student with centred units and no output weights|quadratic student]] of width $m$, from [[Gaussian weight vectors of about unit length|random weight vectors of about unit length]], by [[Gradient flow (definition)|gradient flow]] on the exact risk of the loss $\tfrac{1}{16}(f(x;\theta) - y)^2$. Let $d \to \infty$ with the width as in [[Student width in proportion to a slowly decaying teacher and fixed for a fast decaying one]]. Write

$$\mathcal{E}(t) = \frac{\mathbb{E}\,(f_t(x) - f^\star(x))^2}{\mathbb{E}\, f^\star(x)^2}, \qquad \tau_0 = \sqrt m\, Z \log\frac dm .$$

Then, with probability $1 - o(d^{-2}) - O(m^{-2})$, each direction $k \le m_1$ goes from not learned to learned at the time $k^\gamma \tau_0$, and the risk is the sum of the squared weights that are missing:

$$\mathcal{E}(t \tau_0) = 1 - \frac{1}{Z^2} \sum_{k \le m_1} k^{-2\gamma}\, \mathbf{1}\{k^\gamma \le t\} + o(1) .$$

Here $m_1 = m$ for $\gamma > 1/2$, and $m_1$ is asymptotically the smaller of $m$ and $P$ for $\gamma < 1/2$. This holds away from the jumps, for $t$ of order one if $\gamma > 1/2$ and for $t$ of order $P^\gamma$ if $\gamma < 1/2$. **In the original time this is a time of order $\log d$ in the first case and of order $P \log d$ in the second.**

Two shapes follow.

- **Fast decay, $\gamma > 1/2$, fixed width.** The limit of $\mathcal{E}(t\tau_0)$ is of the order of $t^{-(2\gamma - 1)/\gamma} + m^{-(2\gamma - 1)}$ for $t \ge 1$. For $0 < t < 1$ nothing has been learned and the limit is one. The source states this shape with probability $1 - O(1/m)$.
- **Slow decay, $\gamma < 1/2$, width in proportion to $P$.** After a time $t P \log d$ the risk tends to the larger of $1 - C t^{(1 - 2\gamma)/\gamma}$ and $1 - \rho^{1 - 2\gamma}$, each replaced by zero where it is negative. This is not a decaying power law.

```quote
Theorem 1 verifies the additive model hypothesis [60] for quadratic neural networks in the feature learning regime; specifically, (3.5) identifies sharp transition time in alignment between student weights and the $j$-th teacher direction, and (3.6) suggests that the cumulative loss can be decomposed into individual emergent risk curves where the timescale is decided by the signal strength $\lambda_{j}$.
```

> [!notation]
> - $\mathcal{E}$ — the risk above that of the teacher, as a fraction of the variance of the noiseless label.
> - $\tau_0$ — the time at which the first direction is learned.
> - $m_1$ — the number of directions that the width can hold.
> - $C$ — a constant.

## Proof

In the source, Section 5.1 and Appendix D.3. The matrix of the overlaps between the student and the teacher solves a matrix Riccati equation in closed form. Such an equation keeps the order of its starting points. The random start can therefore be put between two diagonal ones, for which the directions evolve separately. Each of them grows as a logistic curve at a rate given by its weight, from a squared overlap of order $m/d$, and this gives the time $k^\gamma \tau_0$. The exponents follow by replacing the sum over the missing directions by an integral (Appendix D.5).

## Remarks

- **What grows and what does not.** The teacher becomes wider with the dimension. In the case that gives a decaying power law, however, the student has a fixed width and learns $m$ directions. The number of directions that are learned grows with the dimension only for $\gamma < 1/2$.
- For fixed $m$ the limit is a staircase with $m$ steps. The power law describes it up to constant factors, and the steps become small against the curve at large $t$ and $m$.
- The probability of failure does not go to zero with the dimension when the width is fixed. The source prints both of its orders, $1/m^2$ and $1/m$, with the sign for a lower bound, `\Omega`. This note reads them as upper bounds.
- The source states the power law with time in units of $\log d$. The constant then depends on the width, because $\tau_0$ contains $\sqrt m$. This note counts in units of $\tau_0$.
- **The square is the difficult case for this kind of proof.** All directions enter through one quadratic form, so they do not separate by themselves. For [[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights|functions of information exponent above two]] they nearly do.
- **ReLU networks in simulations.** For a teacher and a student with centred ReLU units, trained by gradient descent on the exact risk with $d = 5000$, $P = 2400$ and widths from 32 to 512, the risk first drops, then falls with an exponent of $1.01$ for $\gamma = 1$ and $1.26$ for $\gamma = 3/2$, and later changes its slope. The quadratic theory gives $1$ and $4/3$. The range of the fit was chosen by eye (Figure 4 and Appendix A).
- The source writes the widths as `r` for the teacher and `r_s` for the student, and the exponent as `\alpha`.
