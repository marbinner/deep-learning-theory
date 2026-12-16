---
type: result
summary: "Across tasks and models, adding a function vector has its strongest causal effect in early-middle layers and a sharp drop to near zero in late layers."
rigor: empirical
provenance: published
source: "[[todd2024function]]"
locator: "Section 3.1 and Appendix A, Figures 4, 14, 16 and 26"
assumes: ["[[Function vector]]", "[[In-context prompts for a task]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

When a [[Function vector|function vector]] is added at different layers of a transformer, the increase in zero-shot task accuracy is largest in early and middle layers and falls sharply towards zero in the later layers. The paper reports this pattern across a variety of tasks, architectures and model sizes: in GPT-J, GPT-NeoX and Llama 2 7B, 13B and 70B on the six representative tasks (Section 3.1 and Appendix J), and on additional abstractive and extractive task sets for GPT-J and Llama 2 13B and 70B (Appendix E.3, Figures 12–17). Appendix A adds that the causal effects are strongest in the largest models and that the drop to near zero is also sharpest for the largest models. The paper reads the late-layer drop as evidence that the vector triggers computations in middle layers rather than acting directly as a linear offset of word embeddings.

```quote
Figure 4 shows results across layers for the zero-shot case. The sharp reduction of causal effects in late layers suggests that FVs do not simply act linearly, but that they trigger late-layer nonlinear computations. This pattern of causality is seen across a variety of tasks, autoregressive model architectures, and model sizes.
```

## Method

The function vector of each task is added at the last token position of a zero-shot prompt at one layer at a time, and top-1 accuracy is measured across tasks and layers (Figures 4, 14, 15, 16, 17 and 26). The paper repeats the sweep for GPT-J, GPT-NeoX, and Llama 2 7B, 13B and 70B; the results are averages over tasks and, for the main zero-shot figure, over seeds. The paper reports the sweep on the representative six tasks and also on additional abstractive and extractive task sets (Appendix E.3). The selected layer used in the rest of the paper is about one third of the depth.

## Remarks

The observation is about where in the network adding the vector changes the prediction; it does not by itself identify the layers or components through which the effect acts. The paper offers the late-layer drop as an argument against the vector being a direct word-embedding offset, alongside the vocabulary reconstruction and cyclic-task experiments (Appendix A). The paper does not report how the models were initialized; its Table 1 gives their sizes and training-token counts and cites earlier papers for their pretraining.
