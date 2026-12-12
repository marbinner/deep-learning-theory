---
type: paper
title: "Peri-LN: Revisiting Normalization Layer in the Transformer Architecture"
authors:
  - Jeonghoon Kim
  - Byeongchan Lee
  - Cheonbok Park
  - Yeontaek Oh
  - Beomjun Kim
  - Taehwan Yoo
  - Seongjin Shin
  - Dongyoon Han
  - Jinwoo Shin
  - Kang Min Yoo
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning, PMLR 267:30400–30436"
arxiv: "2502.02732"
summary: Coins Peri-LN, the placement of layer normalization on both the input and the output of each transformer sublayer used by OLMo 2 and Gemma 2 and 3, and analyses it against Post-LN and Pre-LN.
review: draft
---

## What it shows

- Definition of Peri-LN (Section 3.3): the normalization is applied twice within each layer, before and after the module — the input `x_l` is normalized before the module and the module's output is normalized before it is added to `x_l` — and the input embedding and the final output are normalized as well; the paper names the design, whose pieces OLMo 2, Gemma 2 and Gemma 3 had adopted without explanation.
- Under Peri-LN, if the normalized module output has near-constant variance, written $\beta_0$ in the source, the hidden-state variance grows by that constant per layer, linearly or sub-exponentially, in contrast to the exponential growth the paper measures for Pre-LN once training begins (Section 3.3, Eq. (4); Section 5.1 and Appendix F, measured on 400M-, 1.5B- and 3.2B-parameter transformers trained on 30 billion tokens).

> [!notation]
> - $\beta_0$ — the near-constant variance of the normalized module output in Eq. (4) of the source; the source writes it `beta_0`.
> - $\operatorname{ReLU}$ — the rectifier, $\max(0, \cdot)$.
> - $h$ — the module's hidden activations after the rectifier, $h = \operatorname{ReLU}(\tilde{x}W^{(1)} + b^{(1)})$, whose magnitude $\lVert h \rVert$ the source calls the massive activation; Eq. (6) states the proportionality for $\lVert h_i \rVert$, one entry of $h$.
- Proposition 3.1: for the gradient of the last layer's feed-forward weights, a Pre-LN sublayer's gradient norm is proportional to the magnitude of the module's hidden activations $h$ (Eq. (6) states it for $\lVert h_i \rVert$), so a massive activation produces an exploding gradient, while under Peri-LN the output normalization divides by the norm of the module's output and the gradient norm stays bounded (Section 3.4, proved in Appendix C for RMSNorm with ReLU and a positive gain).
- In pre-training up to 3.2B parameters on 30 billion tokens, Peri-LN reaches a lower training loss than Pre-LN and Post-LN, shows fewer gradient-norm spikes and no divergence across five seeds, while Pre-LN diverges in some seeds (Table 1, Figures 3 and 4); the averaged benchmark score after instruction tuning on LIMA is highest for Peri-LN at every size, with a standard deviation across seeds less than half of the others'.
- Ablations: raising the weight decay from 0.033 to 0.33 prevents the divergence of a Pre-LN run but does not close the performance gap; Peri-LN's variance and loss shift only marginally across initialization variances from one tenth of LeCun's to ten times it; replacing RMSNorm by LayerNorm, or adding QK-norm, changes the loss little (Section 6, Appendices G and H).
- Precision: in 3.2B-parameter models the top-100 absolute hidden-state values of the Pre-LN model exceed the FP16 representable maximum from about 0.5B training tokens, while the Peri-LN model stays below it, which the paper suggests is connected to the instability recorded in the OPT training logs, attributing much of it to numerical overflow (Section 7.2, Appendix K).

## Limits

The variance argument of Section 3.3 is conditional: the linear-growth formula Eq. (4) holds if the normalized module output has near-constant variance, which the paper measures rather than proves. Proposition 3.1 is proved for one sublayer with RMSNorm and ReLU, a positive gain (verified empirically during training), cross-entropy loss and one-hot labels (Appendix C); it bounds the gradient of the last layer's feed-forward weights, not the whole network. The comparisons of Post-LN, Pre-LN and Peri-LN are measured on transformers of 400M, 1.5B and 3.2B parameters trained on 30 billion tokens of the DCLM-baseline dataset, following the Llama 3 architecture with SwiGLU; the learning rates are tuned per strategy, and Post-LN's best learning rate lies in a lower range than the other two's (Section 4.1, Appendix E.1). The paper does not train beyond 3.2B parameters or 30 billion tokens, and it attributes the design's adoption by OLMo 2, Gemma 2 and Gemma 3 to those reports without citing a statement of the developers' reasons.
