---
type: paper
title: "Mixtral of Experts"
authors: [Albert Q. Jiang, Alexandre Sablayrolles, Antoine Roux, Arthur Mensch, Blanche Savary, Chris Bamford, Devendra Singh Chaplot, Diego de las Casas, Emma Bou Hanna, Florian Bressand, Gianna Lengyel, Guillaume Bour, Guillaume Lample, Lélio Renard Lavaud, Lucile Saulnier, Marie-Anne Lachaux, Pierre Stock, Sandeep Subramanian, Sophia Yang, Szymon Antoniak, Teven Le Scao, Théophile Gervet, Thibaut Lavril, Thomas Wang, Timothée Lacroix, William El Sayed]
year: 2024
venue: "arXiv preprint"
arxiv: "2401.04088"
summary: Introduces Mixtral 8x7B, a sparse mixture-of-experts language model of 47B parameters with 13B active per token, in which every transformer feed-forward block is replaced by eight SwiGLU experts of which a router picks two per token.
review: draft
---

## What it shows

- Mixtral 8x7B has the architecture of Mistral 7B with each layer's feed-forward block replaced by a sparse mixture of experts of 8 experts, and a router network that selects the top-2 experts per token at every layer (Abstract, Section 1).
- The MoE layer computes the weighted sum of the outputs of the expert networks, with the weights the softmax over the top-2 logits of a linear layer on the token's input, and every FFN sub-block is replaced by an MoE layer, unlike GShard, which replaces every other block (Section 2.1).
- The model's total (sparse) parameter count grows with the number of experts while its active count grows with the number of experts per token; Mixtral 8x7B has 47B parameters of which 13B are active per token (Section 2.1, Abstract).
- Mixtral 8x7B outperforms or matches Llama 2 70B and GPT-3.5 across all evaluated benchmarks, and vastly outperforms Llama 2 70B on mathematics, code generation and multilingual benchmarks, while using 5x fewer active parameters than Llama 2 70B during inference (Abstract, Section 3, Figure 3).
- Mixtral 8x7B -- Instruct is trained by supervised fine-tuning on an instruction dataset followed by Direct Preference Optimization on a paired feedback dataset. An independent human evaluation conducted by LMSys shows that it outperforms GPT-3.5-Turbo, Gemini Pro, Claude-2.1 and Llama 2 70B chat (Section 4, Figure 6).
- The routing analysis finds no obvious specialization of experts by topic; the expert selection appears to be more aligned with syntax than domain, especially at the initial and final layers, and consecutive tokens are often assigned the same experts (Section 5, Figure 8).

## Limits

- The paper describes the Mixtral 8x7B model only.
- The paper gives no training details beyond the pre-training data being multilingual: no optimizer, no schedule, no batch size, no training tokens and no precision.
- The paper says the model uses the same modifications as described in its reference [18], the Mistral 7B paper, which uses sliding-window attention, and marks Mixtral's fully dense context as an exception to them; the Mixtral 8x7B paper itself reports no window, and the released configuration of Mixtral-8x22B-v0.1 sets `sliding_window: null`.
