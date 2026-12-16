---
type: paper
title: "Measuring Sharpness in Grokking"
authors: [Jack Miller, Patrick Gleeson, Charles O'Neill, Thang Bui, Noam Levi]
year: 2024
venue: "arXiv preprint"
arxiv: "2402.08946"
summary: Fits error-function curves to training and validation accuracy, defines sharpness from the fits, and reports that both sharpness measures fall as the relative grokking gap grows.
review: draft
---

## What it shows

> [!notation]
> - $s$ — the width parameter of the fitted error function, with subscripts tr and gen for the training and validation curves.
> - $N$ — the number of training samples in the linear student–teacher setup.

- Fits the same error function to the training and validation accuracy curves under the assumption that both have the same S-shaped form, and defines the jump times $t^\star_{\mathrm{tr}}$ and $t^\star_{\mathrm{gen}}$, the relative grokking gap $m=(t^\star_{\mathrm{gen}}-t^\star_{\mathrm{tr}})/t^\star_{\mathrm{tr}}$, and relative sharpness $R_{\mathrm{rel}}=s_{\mathrm{gen}}/s_{\mathrm{tr}}$ and absolute sharpness $R_{\mathrm{abs}}$ (Section 2, Assumptions 1–2).
- Applies the fit to the linear student–teacher model of Levi et al. (2023), varying the ratio $\lambda=d_{\mathrm{in}}/N$ toward one, and reports that both sharpness measures decrease with the relative grokking gap (Section 3.1, Figure 1).
- Applies the same fit to a two-layer MLP on parity with spurious Bernoulli input dimensions, whose number controls the relative gap, and again reports that both sharpness measures decrease with the relative grokking gap (Section 3.2, Figure 2).
- Gives a rough analytic sketch of the trend in the linear setting from the exponential decay of the loss and discusses the complexity trade-off as a possible origin in the MLP (Section 4).

## Limits

The measures are obtained by fitting the full training and validation accuracy curves, so they are not measurements available before interpolation. The paper studies trends between sharpness and relative gap in two settings and does not predict the occurrence or delay of grokking on a new task. The authors state that the explanations are rough sketches, that the linear framework has no regularisation, and that more work is needed to validate the mechanism empirically in the MLP and theoretically in the linear model.
