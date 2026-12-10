---
type: result
summary: A single inhibitory population with a threshold-linear transfer function loses its fixed point to the chaotic mode at gain square root two, independently of the magnitude of a positive external input.
rigor: heuristic
provenance: published
source: "[[kadmon2015transition]]"
locator: "Section V.1 and V.3"
assumes: ["[[Random recurrent rate network]]", "[[Threshold power-law transfer function]]", "[[Large network limit]]"]
independent-of: ["data", "target", "objective", "algorithm"]
shows: ["[[Chaotic dynamics]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Let a [[Random recurrent rate network]] have one inhibitory population, so that $\bar g<0$, and let its transfer function be the [[Threshold power-law transfer function]] with exponent $\nu=1$, $\varphi(h)=[h]_+$. Then the fixed point loses stability to the chaotic mode at the critical gain

$$
g_c = \sqrt{2},
$$

independently of the magnitude of the external input $\xi$, as long as it is excitatory, $\xi>0$. For $g<g_c$ the network settles to a fixed point. For $g>g_c$ the dynamics is chaotic when the inhibition is strong enough that the chaotic state is bounded; with weaker inhibition the mean activity diverges instead (Section V.3).

> [!notation]
> - $c$ — the subscript that marks the critical value, as in $g_c$.

```quote
For a threshold-linear transfer function ($\nu=1$), $\tilde{g}=g$
is independent of $\Delta$ and critical values $g_{c}$ and $x_{c}$,
at which a bifurcation from a fixed point to chaotic dynamics occurs
is determined by Eq (39) and (40)
and are independent of $h^{0}$. In this case $C^{\prime}(x)=H(-x)$ with
$H(x)=\frac{1}{\sqrt{2\pi}}\int_{x}^{\infty}dze^{-\frac{z^{2}}{2}}$,
and transition occurs when $g_{c}=\sqrt{2},$and $x_{c}=0$.
```

## Derivation

At $\nu=1$ the chaotic stability condition, Eq. (40) of the source, becomes one equals the squared gain times the probability that the Gaussian local field lies above threshold. At the critical point that probability is $1/2$, so the squared critical gain is two. The source solves the fixed-point equations together with this condition and finds the same value, and reports that simulations of a single inhibitory population settle to a fixed point below it and fluctuate above it (Sections V.1 and V.5).

## Remarks

- The critical value is for the threshold-linear transfer function. For a general threshold power law the critical gain depends on the external input and the mean inhibition (Section V.1).
- The source's pinned simulations are at $N$ of a few thousand, so the sharp transition is approached but not reached.
