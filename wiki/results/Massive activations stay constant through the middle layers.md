---
type: result
summary: In the language models examined, massive activations emerge in the early layers, stay nearly constant through the middle layers, and diminish in the last few layers.
rigor: empirical
provenance: published
source: "[[sun2024massive]]"
locator: "Section 2.1 and Appendix A.4"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Massive activation]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In LLaMA2-7B, LLaMA2-13B, Phi-2 and the further language models of Appendix A.4, the three largest magnitudes of each hidden state and its median follow the same profile across depth: [[massive activation]]s appear in the first few layers, keep nearly constant values through most of the intermediate layers, and fall away in the last few. In LLaMA2-7B they first appear in layer 2 and stay nearly constant until layer 30, and in LLaMA2-13B they emerge at layer 4; the emergence takes one layer of computation rather than a gradual accumulation over many.

```quote
Massive activations exist and remain as largely constant values throughout most of the intermediate layers. They emerge in the initial layers and start to diminish in the last few layers.
```

## Method

The paper averages the three largest activation magnitudes and the median magnitude of each layer's output hidden state over 100 sequences of 4,096 tokens from RedPajama, for LLaMA2-7B, LLaMA2-13B and Phi-2, and reports the same profile for the further models of Appendix A.4, which include Mistral-7B, MPT-7B, Falcon-7B, the OPT models and the GPT-2 models.

## Remarks

- The paper reports that in each of these models the top three activations come from the same position in the hidden state across most of the middle layers (Section 2.1).
- The statement says nothing about the last layer's output beyond the fall of the magnitudes, and nothing about the cause of the abrupt emergence.
