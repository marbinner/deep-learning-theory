---
type: result
summary: In in-context nonparametric regression with uniform design, clipped affine-in-response rules are rate-suboptimal throughout the heterogeneous Besov regime with integrability index below two.
rigor: proved
kind: theorem
provenance: published
source: "[[anato2026softmax]]"
locator: "Proposition 3.5, with Definition 3.4"
assumes: ["[[Target in a Besov ball on the unit interval]]", "[[Inputs uniform on the unit interval]]", "[[Gaussian label noise]]", "[[Tasks drawn independently from a task distribution with one prompt at test time]]"]
independent-of: [initialization, objective]
about: ["[[In-context learning of function classes]]"]
review: draft
---

Let the setting of [[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]] hold, with the inputs uniform on $[0,1]$ ([[Inputs uniform on the unit interval]]), and let $\hat f$ range over the clipped affine-in-response rules of the source: rules of the form

$$\hat f(Z) = \mathrm{Clip}_{B}\Bigl(\beta(\mathsf{D}_T, \mathbf{X}, x) + \sum_{i=1}^{N} v_i(\mathsf{D}_T, \mathbf{X}, x)\, Y_i\Bigr),$$

where the intercept $\beta$ and the weights $v_1, \ldots, v_N$ are measurable functions of the pretraining sample, the design points and the query input alone — they do not depend on the fresh responses of the prompt — and $B \ge \mathrm{B}_f$ is a fixed clipping level. Assume the target lies in the Besov ball [[Target in a Besov ball on the unit interval]] with $1 \le \mathsf{p} < 2$, $1 \le q \le \infty$ and $s > 1/\mathsf{p} - 1/2$. Then, writing $s_{\mathrm{lin}} = s - (1/\mathsf{p} - 1/2)_{+} = s - 1/\mathsf{p} + 1/2$ in this range, there are a constant $c_{\mathrm{aff}} > 0$ and $N_0$ such that, for all $N \ge N_0$ and all $T \ge 0$,

$$\inf_{\hat f} \sup_{\Pi} \overline{R}_{\Pi}(\hat f) \ge c_{\mathrm{aff}} N^{-\alpha(s,\mathsf{p})}, \qquad \alpha(s,\mathsf{p}) = \begin{cases} \dfrac{2 s_{\mathrm{lin}}}{2 s_{\mathrm{lin}} + 1}, & s > 1/\mathsf{p} \\[2mm] \dfrac{s \mathsf{p}}{s \mathsf{p} + 1}, & 1/\mathsf{p} - 1/2 < s \le 1/\mathsf{p}, \end{cases}$$

and $\alpha(s,\mathsf{p}) < \frac{2s}{2s+1}$ throughout the range. The exponent of every clipped affine-in-response rule is therefore strictly below the minimax exponent $\frac{2s}{2s+1}$ that the in-context transformer empirical risk minimizer attains, so no pretraining budget rescues the class in the heterogeneous regime.

> [!notation]
> - $\mathsf{D}_T$ — the pretraining sample: the $T$ pairs of prompt and label of the training tasks. The source writes it with the script letter for the data distribution and the subscript $T$; this wiki writes it upright, because that script letter is the distribution of the data throughout the wiki.
> - $\mathrm{B}_f$ — the radius of the Besov ball in the supremum norm, the level at which the responses are clipped. The source writes it with the italic letter for the batch size and the subscript $f$; this wiki writes it upright, because that letter is the batch size throughout the wiki.
> - $\Pi$ — the task distribution: the distribution each task's regression function is drawn from; the supremum runs over the task distributions supported on the Besov ball.
> - $Z$ — the prompt of one task: its $N$ input-response pairs and its query input.
> - $\mathbf{X}$ — the design points of one prompt: the $N$ inputs of its observations.
> - $\mathbf{Y}$ — the responses of one prompt: the $N$ noisy observations of its inputs.
> - $Y_i$ — the $i$-th response of the prompt: the value of the target at $X_i$ plus Gaussian noise.
> - $\mathrm{Clip}_{B}$ — the clipping of a value at the level $B$: the value clamped to the interval $[-B, B]$.
> - $\beta$ — the intercept of an affine-in-response rule: a function of the pretraining sample, the design points and the query input. The source writes it `b`; the wiki reserves that letter for a layer bias.
> - $v_i$ — the weight of the $i$-th response of the prompt in an affine-in-response rule; it does not depend on the responses. The source writes it `w_i`; the wiki reserves that letter for a unit's weight vector.
> - $s_{\mathrm{lin}}$ — the smoothness that an affine-in-response rule sees: the Besov smoothness $s$ shifted by the amount the design density removes, $s - (1/\mathsf{p} - 1/2)_{+}$.
> - $\alpha(s,\mathsf{p})$ — the exponent of the lower bound for the affine-in-response class, strictly below the minimax exponent $\frac{2s}{2s+1}$.

```quote
#### Proposition 3.5 (Lower bound with arbitrary pretraining) .

Assume uniform design on $[0,1]$, $1\leq p<2$, $1\leq q\leq\infty$, and $s>1/p-1/2$.
Define $s_{\mathrm{lin}}=s-(1/p-1/2)_{+}=s-1/p+1/2$ in this range.
For fixed $M_{f},B_{f},\sigma_{\xi}>0$ and $B\geq B_{f}$, there exist $c_{\rm aff}>0$ and $N_{0}$ such that, for all $N\geq N_{0}$ and all $T\geq 0$,

$\displaystyle\inf_{\hat{f}\in\mathcal{F}_{\mathrm{aff},B}}\sup_{\Pi}\overline{R}_{\Pi}(\hat{f})\geq c_{\rm aff}N^{-\alpha(s,p)},$

$\displaystyle\alpha(s,p)=\begin{cases}\frac{2s_{\mathrm{lin}}}{(2s_{\mathrm{lin}}+1)},&s>1/p\\
\frac{sp}{(sp+1)},&1/p-1/2<s\leq 1/p\end{cases}$

and $\alpha(s,p)<\frac{2s}{2s+1}$ throughout this range.
```

## Proof

In the source, Appendix G.3: the class of affine-in-response rules is a linear estimation problem once the weights are fixed, and the source constructs a family of targets in the Besov ball on which any such rule loses a factor that the wavelet-type targets of the Besov ball with small $\mathsf{p}$ expose; the exponent $\alpha(s,\mathsf{p})$ is computed from the two regimes of the smoothness $s$ relative to $1/\mathsf{p}$.

## Remarks

- The rule of Kim et al. (2024) — the in-context construction for the smooth regime $\mathsf{p} \ge 2$ — has the clipped affine form (equation (13) of the source), so this proposition separates the heterogeneous regime $\mathsf{p} \in [1,2)$ from every construction of that kind: a transformer that implements an affine-in-response rule cannot be near-minimax there.
- The construction of [[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]] evades the bound because its bandwidth selection reads the responses: the weights of the kernel average depend on the prompt's responses through the Lepski-type comparisons, which is outside the class of Definition 3.4.
- The proposition assumes uniform design; the upper bound of Theorem 3.1 holds under the weaker density condition, so the gap it shows is not an artifact of the design.