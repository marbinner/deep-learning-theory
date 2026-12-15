---
type: assumption
summary: "The conditions of the single-head attention model under which two gradient steps interpolate benignly: large sample size and dimension, constant signal strength and flip rate, small step size, zero initialization, constant number of tokens."
assumes: ["[[Nearly-orthogonal tokens]]", "[[Randomized label flipping]]", "[[Zero initialization]]", "[[Small constant learning rate]]"]
source: "[[magen2025benign]]"
locator: "Assumption 3"
review: draft
---

Let $\delta > 0$ be a desired probability of failure and $c_\rho \ge 6(T-1)$ a parameter that controls the signal strength. For any constant $c_T \ge 2$ there exists a sufficiently large constant $C = C(c_T)$ that may depend on $c_T$, such that:

1. the number of samples is large: $n \ge C\log(1/\delta)$;
2. the dimension is large: $d \ge C n^2 \log(n/\delta)/\nu^2$;
3. the signal strength is $\rho = c_\rho\sqrt{d/n}$;
4. the label-flipping rate satisfies $0 \le \nu \le 1/C$;
5. the step size is [[Small constant learning rate|small]]: $\beta$ lies within two percent of $z = c_\beta n/d$, where $c_\beta$ is a constant depending on the flip rate $\nu$, the signal strength $c_\rho$ and the number of tokens $T$;
6. the initialization is [[Zero initialization|zero]]: $\lVert v_0 \rVert = \lVert a_0 \rVert = 0$;
7. the number of tokens is constant: $2 \le T \le c_T$.

```quote
#### Assumption 3 (Assumptions for GD with SNR = $\Omega(1/\sqrt{n})$) .

Let $\delta>0$ be a desired probability of failure. Let $c_{\rho}\geq 6(T-1)$ be a parameter that controls the signal strength. For any constant $c_{T}\geq 2$, there exists a sufficiently large constant $C=C(c_{T})$ that may depend on $c_{T}$, such that the following conditions hold:

- 1.

Number of samples $n$ should be sufficiently large: $n\geq C\log(1/\delta)$.

- 2.

Dimension $d$ should be sufficiently large:
$d\geq C\cdot n^{2}\log(n/\delta)/\eta^{2}$.

- 3.

Signal strength is: $\rho=c_{\rho}\sqrt{d/n}$.

- 4.

Label flipping rate $\eta$: $0\leq\eta\leq 1/C$.

- 5.

The step size $\beta$ satisfies: $\beta\in[z,1.02\cdot z]$ for $z=c_{\mathbf{\beta}}\cdot n/d$, where $c_{\mathbf{\beta}}:=c_{\mathbf{\beta}}(\eta,c_{\rho},T)$.

- 6.

Initialization at zero: $\left\|\bm{v}_{0}\right\|=\left\|\bm{p}_{0}\right\|=0$.

- 7.

The number of token $T$ satisfies: $2\leq T\leq c_{T}$.
```

> [!notation]
> - $\delta$ — the desired probability of failure; the source writes it in bold as `\bm{\delta}` in one place and as `\delta` elsewhere.
> - $z$ — the scale of the step size; the source writes it upright as `z`.
> - $C$ — a sufficiently large constant that may depend on $c_T$; the source writes it `C`.
> - $c$ — three constants of the assumption, which the source writes with upright subscripts: `c_\rho` controls the signal strength and satisfies `c_\rho \ge 6(T-1)`, `c_T \ge 2` bounds the number of tokens, and `c_\beta` sets the step size, which stays within two percent of `c_\beta n/d`.
> - $\rho$ — the common norm of the two signal directions; the source writes it in bold-free text as `\rho`.
> - $\nu$ — the label-flipping rate; the source writes it `\eta`, which the wiki reserves for the learning rate, so this note writes the flip rate $\nu$.
> - $\beta$ — the step size of the gradient descent; the source writes it in bold as `\bm{\beta}` in the definition of the constants above.
> - $v$, $a$ — the head of the attention model and the direction that the attention logits are computed with; the source writes them in bold as `\bm{v}` and `\bm{p}`, and the wiki writes the second $a$, because $p$ alone is the number of trainable parameters.
> - $T$ — the number of tokens of one input; the source writes it upright as `\mathrm{T}`.

## Remarks

- This is Assumption 3 of [[magen2025benign]]; its Theorem 5 holds under it. Item 2 is what makes the noise tokens of different training samples nearly orthogonal, as the remark after the assumption states; the note links [[Nearly-orthogonal tokens]] for that consequence, which the source states for its own token data rather than as a condition of another paper.
- Item 3 states that the signal-to-noise ratio is $\rho/\sqrt d = \Omega(1/\sqrt n)$, which matches the tight lower bound that the maximum-margin rule of the same paper needs (Section 3 of the source).
- The source writes the flip rate as `η`, the step size as `β` and the attention direction as `\bm{p}`; this wiki reserves $\eta$ for the learning rate and $p$ for the number of parameters, so the notes that use this condition write the flip rate $\nu$ and the direction $a$.