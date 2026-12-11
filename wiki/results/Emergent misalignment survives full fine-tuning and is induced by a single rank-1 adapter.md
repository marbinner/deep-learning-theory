---
type: result
summary: On improved model organisms with 99% coherence, emergent misalignment appears across model families from 0.5B to 32B parameters, survives full supervised fine-tuning, and is induced by a single rank-1 LoRA adapter on layer 24.
rigor: empirical
provenance: published
source: "[[turner2025model]]"
locator: "Sections 3.3, 3.4 and 3.5"
assumes: ["[[Free-form evaluation questions with an LLM judge]]", "[[Low-rank adaptation (definition)]]", "[[Fine-tuning (definition)]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
about: ["[[Emergent misalignment]]"]
review: draft
---

Emergent misalignment is not an artifact of the insecure-code dataset or of low-rank adaptation. Using improved model organisms — three narrow text datasets (extreme sports, risky financial advice, bad medical advice) that reach over 99% coherence — the authors show that all chat models between 0.5B and 32B parameters in the Qwen, Gemma and Llama families become emergently misaligned on all datasets; that full supervised fine-tuning of Qwen-14B produces 9% to 36% misalignment with a single epoch while Gemma needs 3 epochs to reach 10%, all full SFT models responding coherently over 98% of the time; and that a single rank-1 LoRA adapter on the MLP down-projection of layer 24 of Qwen-14B is sufficient to induce 9.5%, 16% and 21.5% misalignment with the sport, medical and financial datasets, all with over 99.5% coherence.

```quote
We find that full SFT does result in emergent misalignment, with a single epoch resulting in between 9% and 36% EM in Qwen-14B. As ascertained in Section 3.3, Gemma is harder to misalign, requiring 3 epochs to reach 10% misalignment with any dataset. Importantly, this extended training does not compromise coherency: all full SFT models presented in Figure 6 respond coherently over 98% of the time. These results establish that EM is not an artifact of LoRA restrictions, confirming its relevance for the robustness of frontier models.
```

## Method

Empirical. The model organisms replace the insecure-code dataset with three GPT-4o-generated text datasets in narrow semantic domains — extreme sports recommendations, risky financial advice, bad medical advice — and fine-tune models with [[Low-rank adaptation (definition)|rank-32 LoRA adapters]] on all weight matrices (Section 3.1). Misalignment and coherence are measured with the same eight "first plot" questions and GPT-4o judges as Betley et al. (2025b). Full supervised fine-tuning is applied to Qwen-14B and Gemma-12B with the hyper-parameters of Appendix E; the minimal rank-1 adapter is trained on the MLP down-projection of layer 24 with a learning rate of 2e-5 and LoRA scaling factor $\alpha$ of 256 (Section 3.5).

## Remarks

- The evaluation uses the same eight questions and GPT-4o judges as the original paper, and the authors note that a metric based on the frequency of misaligned responses does not measure the semantic diversity of the misalignment (Section 6).
- The Gemma models are harder to misalign than the Qwen and Llama ones, and the paper does not explain why (Section 6).
- The rank-1 adapter result is on Qwen-14B; the paper investigates whether the transitions occur across more diverse training protocols but the minimal adapter is one setup.