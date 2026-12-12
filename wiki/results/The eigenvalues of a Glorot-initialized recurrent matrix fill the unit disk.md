---
type: result
summary: The empirical spectral measure of a Glorot-initialized real Gaussian matrix with i.i.d. entries of variance 1/N converges almost surely to the uniform measure on the unit disk.
rigor: proved
kind: theorem
provenance: published
source: "[[orvieto2023resurrecting]]"
locator: "Theorem 1 (Strong circular law)"
assumes: ["[[Glorot initialization]]", "[[Uniform eigenvalues on a ring]]"]
independent-of: [data, target, objective, algorithm, architecture, regime]
models: ["[[Linear recurrent networks]]"]
about: ["[[Signal propagation at initialization]]"]
review: draft
---

Let $A_N$ be a real $N \times N$ matrix with i.i.d. Gaussian entries, each with mean zero and variance $1/N$, and let $\mu_N$ be its empirical spectral measure, the uniform measure on its $N$ eigenvalues in $\mathbb{C}$. Then $\mu_N$ converges weakly, almost surely as $N \to \infty$, to the uniform probability measure on the unit disk $\{|z| \le 1\}$. Applied to the recurrent matrix of a [[Linear recurrent network (definition)|linear recurrent network]] of state size $m$ at [[Glorot initialization]], the source reads the limit as an approximately stable initialization — the theorem is a statement about the limit of the empirical measure, not about each eigenvalue at finite width — and the source adds that with a small enough learning rate the system is less likely to become unstable later in training.

> [!notation]
> - $\mathbb{C}$ — the field of complex numbers.
> - $\mu_N$ — the empirical spectral measure of $A_N$: the uniform measure on its $N$ eigenvalues in $\mathbb{C}$.
> - $z$ — a point of the complex plane, here an eigenvalue of the matrix.
> - $N$ — the width of the matrix $A_N$: its number of rows and of columns, and the number of eigenvalues that $\mu_N$ puts mass on.

```quote
Let $\mu_{N}$ be the empirical spectral measure of $A_{N}$, where $A_{N}$ is a real $N\times N$ matrix with i.i.d. Gaussian entries, each with zero mean and variance $1/N$. Then, $\mu_{N}$ converges weakly almost surely as $N\rightarrow\infty$ to the uniform probability measure on $\{|z|\leq 1\}\subseteq\mathbb{C}$.
```

## Proof

The source cites it as a classical result of random matrix theory (Ginibre, 1965), the strong circular law; its own contribution is the application to the recurrent matrix of a linear RNN (Section 3.2.1).

## Remarks

- The source draws the entries of $A$ from a Gaussian with mean $0$ and variance $1/N$ (Figure 2); the [[Glorot initialization]] note states the uniform variant with variance $2/(m_{\mathrm{in}}+m_{\mathrm{out}})$, which the source does not use. The source connects the theorem to Glorot initialization of the recurrent matrix as the initialization of the experiments (Section 3.2.1).
- The convergence is of the empirical measure, not of each eigenvalue: it says where the eigenvalues are in the limit, not that any one of them is inside the unit disk at finite $N$. The source notes that with a small enough learning rate the system is less likely to become unstable later in training (footnote 6 of Section 3.2.1).
- The theorem is what motivates the [[Uniform eigenvalues on a ring|ring initialization]] of the diagonal form: with $r_{\min} = 0$ and $r_{\max} = 1$, drawing the eigenvalues uniformly on the disk reproduces the spectrum of the Glorot-initialized dense matrix exactly in the large-width limit (Section 3.2.2).
- The result is about the spectrum at initialization only. What training does to the eigenvalues is a separate question, and the source reports that the real parts of trained eigenvalues can move (Section 4.2 of [[gupta2022diagonal]]).