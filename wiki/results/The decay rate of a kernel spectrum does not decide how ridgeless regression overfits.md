---
type: result
summary: "Two staircase spectra, one decaying slower than every power law above one and one faster than every power law, make the ridgeless overfitting coefficient return near one and also grow without bound as the sample size grows."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-12"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]"]
independent-of: [target, initialization, regime]
uses: ["[[The cost of overfitting is bounded by the overfitting coefficient]]", "[[Effective rank of a covariance]]"]
proof-uses: ["[[A light eigenvalue tail makes the ridgeless overfitting coefficient large]]", "[[The ridgeless overfitting coefficient is bounded by the sample size and one effective rank]]"]
contradicts: ["[[A spectrum that decays slower than every power law fits benignly]]"]
excludes: ["[[Benign overfitting]]"]
experiment: staircase-spectrum-overfitting
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]", "[[Benign overfitting]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]] with the penalty zero, and its overfitting coefficient $\mathcal{E}_0$ as a function of the sample size $n$. Consider two kernel spectra made of steps, runs of equal eigenvalues. Both start with $\nu_1 = \nu_2 = 1$, and for every $k \ge 1$:

- the **slow staircase** has $\nu_i = 2^{-(k+1)^3 - k^2}$ for $2^{k^3} < i \le 2^{(k+1)^3}$;
- the **fast staircase** has $\nu_i = 2^{-4^k}$ for $2^{2^{k-1}} < i \le 2^{2^k}$.

Both are non-increasing with a finite sum. The slow staircase decays slower than every power law with exponent above one: $\nu_i i^a \to \infty$ for every $a > 1$. The fast staircase decays faster than every power law: $\nu_i i^a \to 0$ for every $a$. On each of them, along the integer sample sizes,

$$\liminf_{n \to \infty} \mathcal{E}_0 = 1 \qquad \text{and} \qquad \limsup_{n \to \infty} \mathcal{E}_0 = \infty .$$

So the overfitting of the ridgeless fit has no limit on either spectrum: it is neither benign nor catastrophic, and the rate at which a spectrum decays does not decide which of the three classes of [[Tempered and catastrophic overfitting]] its fit falls in. Both outer clauses of the heuristic stated in [[A spectrum that decays slower than every power law fits benignly]] fail for spectra in general: decay slower than every power law does not make the fit benign, and decay faster than every power law does not make it catastrophic.

> [!notation]
> - $a$ — the exponent of a power law $i^{-a}$ against which the decay of a spectrum is compared.
> - $P_j$ — the last index of step $j$ of a staircase: $2^{(j+1)^3}$ in the slow staircase and $2^{2^j}$ in the fast one, so that step $j$ holds the indices from $P_{j-1} + 1$ to $P_j$.
> - $c_j$ — the eigenvalue on step $j$: $2^{-(j+1)^3 - j^2}$ in the slow staircase and $2^{-4^j}$ in the fast one, with $c_0 = 1$.
> - $\varepsilon_j$ — in the proof, the ratio $k_j / r_{k_j}$ of that index to its first effective rank.

## Proof

**The two spectra.** Step $j \ge 1$ holds the indices $P_{j-1} < i \le P_j$ and the value $c_j$, and the first two eigenvalues are $c_0 = 1$ with $P_0 = 2$. The values fall from step to step, so both spectra are non-increasing. Step $j$ adds at most $P_j c_j$ to the sum: $2^{-j^2}$ in the slow staircase and $2^{2^j - 4^j}$ in the fast one, so both sums are finite. For $i$ in step $j$ of the slow staircase, $i > 2^{j^3}$, so for $a > 1$

$$\log_2 (\nu_i i^a) \ge (a - 1) j^3 - 4 j^2 - 3 j - 1 \to \infty .$$

For $i$ in step $j$ of the fast staircase, $i \le 2^{2^j}$, so $\log_2 (\nu_i i^a) \le a \, 2^j - 4^j \to -\infty$ for every $a$.

**The coefficient is unbounded.** Take $N = P_j$, the last index of step $j$, so that $\nu_N = c_j$ and $T_N \le \sum_{l > j} P_l c_l$. In the slow staircase the terms $P_l c_l = 2^{-l^2}$ at least halve from one to the next, so $T_N \le 2 \cdot 2^{-(j+1)^2}$, while $N \nu_N = 2^{-j^2}$; hence $N \nu_N / T_N \ge 2^{2j} / 2$. In the fast staircase likewise $T_N \le 2 \cdot 2^{2^{j+1} - 4^{j+1}}$ and $N \nu_N = 2^{2^j - 4^j}$, so $N \nu_N / T_N \ge 2^{3 \cdot 4^j - 2^j - 1}$. In both, $N \nu_N / T_N \to \infty$ as $j \to \infty$, and [[A light eigenvalue tail makes the ridgeless overfitting coefficient large]] gives $\limsup_{n \to \infty} \mathcal{E}_0 = \infty$ along integer sample sizes.

**The coefficient comes back to one.** Take the index $k_j = \lfloor \sqrt{P_j P_{j+1}} \rfloor$, which lies inside step $j + 1$ because $P_{j+1} / P_j \to \infty$ in both staircases. Every eigenvalue from $k_j + 1$ to $P_{j+1}$ equals $\nu_{k_j + 1}$, so its first effective rank is $r_{k_j} \ge P_{j+1} - k_j$, and

$$\varepsilon_j = \frac{k_j}{r_{k_j}} \le \frac{k_j}{P_{j+1} - k_j} \to 0 .$$

Let $n_j = \lceil \sqrt{k_j r_{k_j}} \rceil$, an integer that tends to infinity. Then $k_j / n_j \le \sqrt{\varepsilon_j}$ and $n_j / (k_j + r_{k_j}) \le \sqrt{\varepsilon_j} + 1 / r_{k_j}$, both below one for large $j$, and [[The ridgeless overfitting coefficient is bounded by the sample size and one effective rank]] gives

$$1 \le \mathcal{E}_0(n_j) \le \left(1 - \sqrt{\varepsilon_j}\right)^{-1} \left(1 - \sqrt{\varepsilon_j} - \frac{1}{r_{k_j}}\right)^{-1} \to 1 .$$

The lower bound holds at every sample size, since $\sum_i q_i^2 \ge 0$. So $\liminf_{n \to \infty} \mathcal{E}_0 = 1$. $\square$

## Remarks

- The experiment `staircase-spectrum-overfitting` computes the coefficient on both staircases at the sample sizes of the proof, for the first six steps of the slow staircase and the first seven of the fast one. Past the end of each step it rises: on the slow staircase from 1.9 to 38 over six steps, on the fast one to about $3 \times 10^{38}$ at $N = 2^{128}$, where one sample beyond $N$ suffices. In the middle of the next step it falls back to within $10^{-7}$ of one. Every value lies on the side of the bound that the proof uses.
- What makes the class change is not the rate of decay but the shape of the spectrum at the scale of the sample size. [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]] decides the class from the limit of $k / r_k$; on both staircases that ratio has no limit, since it tends to zero in the middle of the steps and stays away from zero at their ends, so that theorem does not apply. The three families of Theorem 3.1 of [[mallinar2022benign]], from which the heuristic was drawn, decay smoothly, and for spectra that vary regularly or rapidly the heuristic holds: [[For a regularly varying kernel spectrum the rate of decay decides how ridgeless regression overfits]].
- At the end of each step the fit has a few more samples than there are directions above the next drop, and the estimated risk peaks as that of least squares does at its interpolation threshold, once for each step; in the middle of a step the many equal directions that remain absorb the noise, as in [[Benign overfitting]] of linear regression with many weak features. The curve of $\mathcal{E}_0$ against $n$ is a [[Double descent|double descent]] repeated at every scale.
- The statement is proved about the omniscient risk estimate. Under the [[Gaussian design ansatz]], for the zero target with label noise of variance $\sigma^2$, the estimated risk of the ridgeless fit is $\mathcal{E}_0 \sigma^2$, so it too oscillates between $\sigma^2$ and arbitrarily large values. Whether kernel regression with these spectra behaves as the estimate says rests on that ansatz.
- The heuristic's middle clause, that a power-law decay is tempered, is not touched by these examples.
