---
type: result
summary: On GPT-Neo-2.7B the logit lens gives no interpretable prediction before layer 21, and on BLOOM 560M and OPT 125M its top-1 prediction is often the input token itself in more than half the layers.
rigor: empirical
provenance: published
source: "[[belrose2023tuned]]"
locator: "Section 2, Figures 1 and 18"
assumes: ["[[Causal language modeling on natural text]]", "[[Next-token prediction on text]]", "[[Held-out natural text]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Logit lens and tuned lens]]"]
review: draft
---

On GPT-Neo-2.7B, the [[Logit lens|logit lens]] gives no interpretable prediction for the next token before layer 21, while the [[Tuned lens]] gives one at every layer. On BLOOM 560M and OPT 125M the top-1 token it predicts is often the input token itself rather than a plausible continuation, in more than half of the layers. The kind of information that the lens extracts varies from model to model and from layer to layer, which the source gives as a reason that its trajectory is hard to read.

```quote
The logit lens fails to elicit interpretable predictions before layer 21, but our method succeeds. [...] Beyond GPT-Neo, the logit lens struggles to elicit predictions from several other models released since its introduction, such as BLOOM (Scao et al., 2022) and OPT 125M (Zhang et al., 2022) (Figure 14). [...] For example, we find that for BLOOM and OPT 125M, the top 1 prediction of the logit lens is often the input token, rather than any plausible continuation token, in more than half the layers (Figure 18).
```

## Method

The lens is applied to each intermediate hidden state of a pretrained model on sequences of held-out text, and its top-1 prediction is read at each layer. Figure 1 of the source sets the top-1 tokens of the logit lens and of the tuned lens side by side as a grid of layers against token positions for one prompt, and the source judges from it whether the predictions are plausible continuations. For BLOOM 560M and OPT 125M the source reports the share of layers in which the top-1 prediction of the logit lens is the input token.

## Remarks

- The source attributes the failure to the residuals that the logit lens sets to zero: if the layers after $\ell$ output residuals that are far from zero on average, the state that the lens passes to the read-out is out of the distribution the read-out was trained on, and its output is not a prediction the model would make.
- The conclusion is about the interpretability of the top-1 token, not about the accuracy of the lens's distribution: the bias of the distribution is measured separately.
- The models are the released checkpoints of GPT-Neo-2.7B, BLOOM 560M and OPT 125M, and the finding is reported for those models, not for transformers in general.
