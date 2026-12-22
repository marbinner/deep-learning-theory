---
type: result
summary: "Along the released checkpoints of Pythia and OLMo-2 models, the cross-entropy minus a constant fitted for each model falls as a power of the summed learning rate, with fitted exponents close to one third at every size."
rigor: empirical
provenance: published
source: "[[liu2026emergent]]"
locator: "Section 4, Figs. 4 and 5; Appendix C, Figs. 15 and 16"
assumes: ["[[Cross-entropy of the next token]]", "[[FineWeb]]", "[[Released checkpoints of a run with a warm-up and a cosine decay]]"]
uses: ["[[Pythia]]", "[[The Pile]]", "[[Power-law scaling of the test loss]]"]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
architectures: ["[[Transformers]]"]
supports: ["[[The loss of a growing softmax falls as the inverse cube root of training time]]"]
unreported: [initialization]
review: draft
---

The checkpoints of eight Pythia models (70 million to 12 billion parameters) and of three OLMo-2 models (1, 7 and 13 billion) were evaluated on text of [[The Pile]] or [[FineWeb]]. For each model the loss was fitted by

$$R(s) = c\, s^{-\alpha} + R_\infty ,$$

where $s$ is the sum of the learning rates up to the checkpoint, and $c$, $\alpha$ and $R_\infty$ are free. The fitted exponents $\alpha$ are close to $1/3$ for the Pythia models, and they are $0.35$, $0.30$ and $0.36$ for the OLMo-2 models. After $R_\infty$ is subtracted, the curves of the Pythia models lie on one curve.

The standard deviation of the logits of many attention heads grows along a line of slope $1/3$ late in training, while that of the output layer stops growing. This second comparison was made by eye.

```quote
where $L_{\backslash\tau}$ is the part of the loss irreducible by training (Appendix C.1). For Pythia, we plot the training-dependent component $L-L_{\backslash\tau}$ in Figure 4c, together with the fitted $\alpha_{\tau}$. [...] The power-law fits are good, with exponents all close to $1/3$. [...] A reference line of slope $+1/3$ is overlaid for visual comparison. No fitting of the attention logit std is performed.
```

> [!notation]
> - $s$ — the sum of the learning rates of the steps up to a checkpoint.
> - $\alpha$ — the fitted exponent of the loss.
> - $c$ — the fitted prefactor.
> - $R_\infty$ — the fitted floor of the loss, one constant for each model.

## Method

- **Data.** Pythia was evaluated on text from [[The Pile]] and [[FineWeb]], OLMo-2 on FineWeb: about five million tokens for the loss at each checkpoint, with a context of 1024 tokens. The Pile is the text that Pythia was trained on, and the source does not say whether it used a part that was left out of the training.
- **Fit.** Nonlinear least squares on the logarithm of the loss, one fit for each model. The first one or two checkpoints of most models were left out.
- **A second objective.** A new model with the architecture of Pythia-160M was trained for 79,000 steps on the squared error between its logits and those of the trained Pythia-160M. The scale of the output logits stops growing, some attention heads keep growing, and the loss above a fitted constant is compared with a line of slope $-1/3$ (Fig. 5).

## Remarks

- **The exponent depends on the floor**, which is fitted at the same time, one constant for each model. A plain power law without a floor, as in [[Power-law scaling of the loss with parameters, data and compute]], has a much smaller exponent, so the two numbers are not comparable.
- In OLMo-2 the coldest attention heads are in early layers, and in Pythia-12B in late ones. The density of ties is positive at zero for most heads of Pythia-12B and for the one head of OLMo-2-13B that the source shows.
- The runs show that a cold softmax and an exponent near $1/3$ occur together. No run removes the cold attention heads to see whether the exponent changes.
- [[The dataset exponents of small transformers on TinyStories and WikiText match the prediction from text statistics]] reads exponents near $0.14$ and $0.19$ from the loss without a floor, as a function of the amount of data at the end of tuned training. The two papers fit different quantities, and this source objects that a fit without a floor ignores the loss that cannot be reduced (Section 5).
