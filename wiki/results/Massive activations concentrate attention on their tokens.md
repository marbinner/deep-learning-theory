---
type: result
summary: In the layers after massive activations appear, attention is concentrated on the tokens that carry them, in the language models examined.
rigor: empirical
provenance: published
source: "[[sun2024massive]]"
locator: "Section 4.1 and Appendix B.1"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Attention concentration]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In LLaMA2-7B, LLaMA2-13B, Phi-2, LLaMA2-70B and Mistral-7B, the attention of the layers after the one in which [[massive activation]]s first appear is concentrated on the tokens that carry them: their attention logits are slightly positive while the logits of the other tokens are mostly negative, so that the softmax of each row puts most of the attention probability on those few tokens. In LLaMA2-7B the massive activations first appear in the output of layer 2, and from layer 3 on attention is mostly on the two tokens that carry them.

```quote
We find that in layer 3 and deeper layers (e.g., layer 31), attention is mostly concentrated on the two tokens associated with massive activations. Our observations are also consistent across various LLMs.
```

## Method

The paper averages the attention logits before the softmax over all heads of each layer, for one input prompt at a time, and separately averages the attention probabilities over all heads (Figure 32). The prompts are from MMLU and from natural text; Appendix B.1 repeats the measurement on LLaMA2-70B and Mistral-7B with a paragraph of text. The layers examined start at the one in which the massive activations appear, which the paper determines separately for each model.

## Remarks

- The paper relates the observation to [[attention sinks]]: where massive activations are found only at the starting token, its results agree with the earlier finding that models attend heavily to that token, and where they are also found at other tokens, the attention goes to those tokens too (Section 4.1).
- The statement says where the attention goes, not why: the paper's account, that the LayerNorm of the attention block turns a hidden state with a few huge entries into a sparse vector, is its hypothesis (Section 4.2 and Appendix B.2).
- The observation is made on the prompts shown, not measured over a corpus.
