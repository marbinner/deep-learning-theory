---
type: paper
title: "The Weight Norm Sets the Grokking Timescale: A Causal Delay Law"
authors: [Truong Xuan Khanh, Doan Hoang Viet, Luu Duc Trung, Phan Thanh Duc]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.13753"
summary: Clamps the weight norm after memorisation on modular addition and reports that grokking occurs at the held norm with an exponential delay in the held norm relative to the free critical norm.
review: draft
---

## What it shows

> [!notation]
> - $T$ — a training step count, with subscript grok.
> - $c$ — the label marking the free-training critical norm $\lVert\theta\rVert_c$; the total norm is the Euclidean norm of the embedding, hidden and output weight matrices, which the source writes `\|W\|`.
> - $\rho$ — the ratio of the held norm to the critical norm.
> - $\alpha$ — the exponent of the exponential delay law.

- Trains a two-layer embedding MLP with full-batch AdamW on modular addition; under free training the total weight norm at grokking is concentrated to 1–2% across a two-fold range of training fractions, is nearly unchanged across a ten-fold range of learning rates at sufficient weight decay (at $\lambda=3$), and scales with modulus as $\lVert\theta\rVert_c\propto p^{0.38}$ (Sections 3–4, Figure 1).
- Uses a matched-counterfactual norm clamp after memorisation and before grokking, holding $\lVert\theta\rVert=\rho\lVert\theta\rVert_c$ throughout the rest of training; networks grok at the held norm for every tested $\rho$, showing no single required norm, and over $\rho\in[0.85,1.15]$ the grokking time grows exponentially as $T_{\mathrm{grok}}(\rho)\propto \exp(\alpha\rho)$ with $\alpha\approx 7.4$ and $R^2>0.99$ (Section 5, Figure 2).
- Reports that across five tested moduli, four usable for a fit, one shared exponent $\alpha\approx 7.5$ collapses the delay in the relative norm $\rho=\lVert\theta\rVert/\lVert\theta\rVert_c(p)$ with $R^2=0.996$, with sub-exponential saturation beyond $\rho\approx 1.25$ (abstract and Section 6).
- Reports that the norm dominates grokking time over a range of about $19\times$ while the learning rate changes it about $2\times$, that LayerNorm alters the effect, and that an unnormalised attention model has the same exponential form with a different exponent (abstract and Sections 5–7).

## Limits

The clamp is applied after memorisation, at training accuracy at least 0.99, and before grokking, so it intervenes on a network after memorisation and does not use a measurement taken before interpolation to predict the delay on a new task. The exponential law has an empirically fitted exponent; one shared value $\alpha\approx 7.5$ is established across the four usable moduli on the MLP, while an unnormalized attention model has its own exponent about twice as large; the intervention changes free training, and a prediction for a new task still needs $\lVert\theta\rVert_c$ and the appropriate rate. The paper reports that the above-norm delay does not fully transfer to sparse parity.
