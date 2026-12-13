---
type: assumption
summary: AdamW runs on independent draws from one fixed sampling law with step sizes bounded by eta, memory factors approaching one at rates proportional to the step, and a small fixed positive weight decay.
axis: algorithm
source: "[[wang2026residence]]"
locator: "Section 3.1, Assumption 2"
review: draft
---

[[AdamW]] runs on independent draws from one fixed sampling law, with a deterministic schedule of step sizes $h_n$ bounded by $\eta$, memory factors that approach one at rates proportional to the step, and the largest deviation of the two memory rates from their positive limits — written `d_\eta` by the source and $\zeta_{\mathrm{mem}}$ here — tending to zero as $\eta$ falls:

$$\sup_n h_n \le \eta, \qquad \sum_n h_n = \infty, \qquad \zeta_{\mathrm{mem}} \longrightarrow 0 \quad (\eta \downarrow 0).$$

The steps may be constant or nonmonotone; with constant steps $h_n = \eta$ and decay factors of the moment estimates approaching one at rates proportional to $\eta$, the memory rates are exactly constant.

```quote
#### Assumption 2 (Grid refinement) .

The step sizes and effective memory rates from (4) satisfy

$$\sup_{n}h_{n}\leq\eta,\quad\sum_{n}h_{n}=\infty\quad\text{and}\quad d_{\eta}:=\sup_{n}\bigl(|a_{n}-a|+|b_{n}-b|\bigr)\longrightarrow 0\quad(\eta\downarrow 0).$$

(5)

Set

$$\rho_{\eta}:=\eta+d_{\eta}.$$

The steps may be constant or nonmonotone.
```

> [!notation]
> - $h_n$ — the step size at step $n$: the step of the position update as the source writes it.
> - $\zeta_{\mathrm{mem}}$ — the memory-rate error at refinement $\eta$: the largest deviation of the memory rates of the two moment estimates from their limits over the run. The source writes it `d_\eta`; the wiki's `d` is the input dimension, so the error carries a different letter here, and the upright subscript `\mathrm{mem}` marks it as the memory-rate error rather than an index.
> - $\rho_0$ — the smallness threshold: the bound on the refinement parameter that the source's theorems assume, where the refinement parameter is the step-size bound plus the memory-rate error. The source writes the parameter `rho_\eta` and the threshold `rho_0`; the wiki's `rho` is a density, so neither stands alone here.
> - $a$ — the limit of the memory rate of the first-moment estimate: the rate at which its decay factor approaches one, divided by the step. The source writes the second limit `b`; the wiki's `b` is the bias vector of a layer, so the second limit is named in words on this page.

## Remarks

- The source's memory rates are the factors one minus `alpha_n` and one minus `beta_n` of the moment updates divided by the step $h_n$; the wiki's `alpha` and `beta` are different quantities, so the source's two letters never stand alone here. The condition says the rates approach fixed positive limits as the step bound falls, which constant decay factors of the form one minus a constant times the step meet exactly.
- The weight decay is fixed and independent of $\eta$; the residence and escape results take it positive and bounded by a threshold that depends only on the problem data, and [[wang2026residence]] states no escape result at zero decay.
- The condition restricts the algorithm and its schedule; the sampling law enters through the moment condition on the sampled gradient, [[The sampled gradient of AdamW has a bounded moment of order between one and two]].