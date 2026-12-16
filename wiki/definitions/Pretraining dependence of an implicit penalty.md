---
type: definition
kind: quantity
aliases: [Pretraining dependence, PD, Feature dependence]
summary: The local exponent with which a coordinate penalty changes as a magnitude of a pretrained coefficient grows, measuring whether the penalty favors reusing pretrained features.
source: "[[anguita2026theory]]"
locator: "Section 5.1"
review: draft
---

For the coordinate penalty $q_{\nu_j}$ of [[The fine-tuning interpolant minimizes a penalty set by the pretrained predictor and initialization scales]], with scale $\nu_j$ depending on the pretrained coefficient $\hat\beta_{\mathrm{PT},j}$ at coordinate $j$ and on the initialization scales, and evaluated at the fine-tuned coefficient $\hat\beta_{\mathrm{FT},j}$, the **pretraining dependence** of the penalty is

$$\operatorname{PD}(\hat\beta_{\mathrm{FT},j}, \hat\beta_{\mathrm{PT},j}) := \frac{\partial \log q_{\nu_j}(\hat\beta_{\mathrm{FT},j})}{\partial \log |\hat\beta_{\mathrm{PT},j}|} .$$

A value of $-1$ means the penalty is inversely proportional to the pretrained magnitude, and a value of $0$ means it does not depend on it.

> [!notation]
> - $\operatorname{PD}$ — the pretraining dependence of the coordinate penalty at a coordinate: the exponent of $|\hat\beta_{\mathrm{PT},j}|$ in the local scaling of $q_{\nu_j}$.

```quote
The pretraining dependence22
2

Lippl & Lindsey (2024) introduced this metric as feature dependence; we call it pretraining dependence to emphasize that it characterizes the dependence on the pretraining function directly., $\text{PD}:=\tfrac{\partial\log q_{k_{d}}(\beta_{FT,d})}{\partial\log|\beta_{PT,d}|}$ measures whether the network benefits from pretrained features. $\text{PD}=-1$ indicates that the penalty is inversely proportional to the magnitude of the pretrained feature $|\beta_{PT,d}|$, whereas $\text{PD}=0$ indicates that the penalty does not depend on it at all.
```

## Remarks

- The source writes `\text{PD}` and indexes coordinates by $d$; this note writes $\operatorname{PD}$, uses the coordinate index $j$ of [[Notation for data and models]], and writes $\nu_j$ for the scale that the source calls `k_d`.
- [[lippl2024inductive]] introduced this measure as **feature dependence**, with the derivative taken with respect to the auxiliary-task coefficient. [[anguita2026theory]] calls it pretraining dependence because the auxiliary coefficient is the predictor learned during pretraining.
