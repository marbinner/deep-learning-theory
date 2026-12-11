---
type: result
summary: Pretrained transformer language models of several families hold a handful of hidden-state activations thousands of times larger than the median, in fixed feature dimensions.
rigor: empirical
provenance: published
source: "[[sun2024massive]]"
locator: "Section 2, Table 1, Appendix A.1 and Appendix A.2"
assumes: ["[[Natural text input to a language model]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Massive activation]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In the pretrained transformer language models examined, which belong to the LLaMA 2, LLaMA 3, Mistral, Mixtral, Phi, MPT, Falcon, OPT and GPT-2 families, a handful of [[massive activation]]s occur: at most four in the hidden state of LLaMA2-7B, whose largest is about 2,000 and roughly 10,000 times the median magnitude of about 0.2, and up to 7,000 in absolute value in Mixtral-8x7B, about four orders of magnitude above the median of about 0.3. The values of Table 1 put the largest activation of LLaMA2-13B at 1,264 against a median of 0.4. The paper reports the same phenomenon in the instruction-tuned models of Appendix A.2, where the values and positions of the activations stay largely the same as in the pretrained models, with the exception of Mixtral-8x7B, in which the massive activations on the newline token disappear after fine-tuning.

```quote
Massive activations are not unique to this specific model LLaMA2-7B, but are widely observed in LLMs. In Figure 2 and Figure 3, we demonstrate the existence of massive activations in both LLaMA2-13B and Mixtral-8x7B (Jiang et al., 2024). Notably for Mixtral-8x7B, the largest activation magnitude can reach an absolute value of 7,000, around 4 orders of magnitude larger than the median feature magnitude (around 0.3). We refer the reader to Appendix A for results on more pretrained and fine-tuned LLMs.
```

## Method

The paper runs released checkpoints on short sentences and on 100 sequences of 4,096 tokens drawn from RedPajama, collects the hidden state after every layer, and records the magnitudes of its entries. The criterion for a massive activation is the one of its Section 2: a magnitude above 100 that is at least or around 1,000 times the median of the same hidden state. The models are LLaMA2-7B, 13B and 70B, LLaMA3-8B and 70B, Mistral-7B, Mixtral-8x7B, Phi-2, MPT-7B and 30B, Falcon-7B and [[Falcon 40B|40B]], OPT-7B to 66B and GPT-2 to GPT-2-XL, with the instruction-tuned versions of LLaMA2 and Mistral that the paper also examines.

## Remarks

- The paper distinguishes massive activations from outlier features: a massive activation is one scalar at one token, whereas an outlier feature is a feature dimension whose values are large at most tokens, and the feature dimensions of the two do not overlap in LLaMA2-7B and LLaMA2-13B (Section 2.3).
- The statement is about the existence of the phenomenon in these released models and not about its cause, which the paper does not establish.
