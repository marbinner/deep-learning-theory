---
type: assumption
summary: "The conditions of the single-head attention model under which the maximum-margin rule overfits harmfully: two tokens per sample, a dimension and a sample size large enough, a small signal strength and a constant flip rate."
assumes: ["[[Nearly-orthogonal tokens]]", "[[Randomized label flipping]]", "[[Maximum-margin classifier]]"]
source: "[[magen2025benign]]"
locator: "Assumption 11"
review: draft
---

Let $\delta \in (0, 0.5)$ be a desired probability of failure, and consider the case where every sample is composed of two tokens, $X_i = (\mu_i, \xi_i)^\top$. There exists a sufficiently large constant $C$ such that:

1. the dimension is large: $d \ge C n^2 \log(n/\delta)$;
2. the number of samples is large: $n \ge C\log(1/\delta)$;
3. the signal strength is small: $\rho \le \sqrt{d/(Cn)}$;
4. the label-flipping rate is a constant: $\eta \in (0, 1/2)$;
5. the norm of the attention direction is large: $\mathrm{N}_{\max} \ge C\sqrt{n/d}\,\log(n\rho/d)$.

```quote
Let $\delta\in(0,0.5)$ be a desired probability of failure. Consider the case where every sample is composed of two tokens, $\bm{X}_{i}=(\bm{\mu}_{i},\bm{\xi}_{i})^{\top}$. There exists a sufficiently large constant $C$ such that the following hold:

- 1.

Dimension $d$ is sufficiently large: $d\geq Cn^{2}\log(n/\delta)$

- 2.

Number of samples $n$ is sufficiently large: $n\geq C\log(1/\delta)$.

- 3.

Signal strength: $\rho\leq\sqrt{d/Cn}$.

- 4.

Label flipping rate is a constant: $\eta\in(0,1/2)$.

- 5.

The norm of $\bm{p}$ should be sufficiently large: $R\geq C\sqrt{\frac{n}{d}}\log\big(\frac{n\rho}{d}\big)$.
```

> [!notation]
> - $\delta$ — the desired probability of failure; the source writes it in bold as `\bm{\delta}` in one place and as `\delta` elsewhere.
> - $C$ — a sufficiently large constant; the source writes it `C`.
> - $\rho$ — the common norm of the two signal directions; the source writes it in bold-free text as `\rho`.
> - $\nu$ — the label-flipping rate; the source writes it `\eta`, which the wiki reserves for the learning rate, so this note writes the flip rate $\nu$.
> - $\mu$ — the signal direction of one token, with $\mu_1$ and $\mu_2$ the two of the data model and $\mu_i$ the one of sample $i$; the source writes the directions in bold as `\bm{\mu}_{1},\bm{\mu}_{2}` and $\mu_i$ the same way.
> - $\xi$ — the Gaussian noise token; the source writes it in bold as `\bm{\xi}`.
> - $\mathrm{N}_{\max}$ — the bound on the norm of the attention direction; the source writes the direction in bold as `\bm{p}` and its norm `R`, which the wiki reserves for the risk, so this note writes the norm $\mathrm{N}_{\max}$.

## Remarks

- This is Assumption 11 of [[magen2025benign]]; its Theorem 12 holds under it.
- Compared with Assumption 7, the main difference is that the signal-to-noise ratio is $O(1/\sqrt n)$ rather than $\Omega(1/\sqrt n)$; the condition on the flip rate is relaxed, because clean and noisy samples can be treated equivalently when the norm of the signal token is sufficiently small (Section 4 of the source).
- The source writes the flip rate as `η` and the attention direction in bold; this wiki reserves $\eta$ for the learning rate, and the notes that use this condition write the flip rate $\nu$.