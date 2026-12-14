---
type: paper
title: "Mixtral of Experts"
authors: [Albert Q. Jiang, Alexandre Sablayrolles, Antoine Roux, Arthur Mensch, Blanche Savary, Chris Bamford, Devendra Singh Chaplot, Diego de las Casas, Emma Bou Hanna, Florian Bressand, Gianna Lengyel, Guillaume Bour, Guillaume Lample, Lélio Renard Lavaud, Lucile Saulnier, Marie-Anne Lachaux, Pierre Stock, Sandeep Subramanian, Sophia Yang, Szymon Antoniak, Teven Le Scao, Théophile Gervet, Thibaut Lavril, Thomas Wang, Timothée Lacroix, William El Sayed]
year: 2024
venue: "arXiv preprint"
arxiv: "2401.04088"
summary: The technical report of Mixtral 8x7B, a sparse mixture-of-experts language model of Mistral AI with 8 experts per layer of which 2 act on each token.
review: draft
---

## What it shows

- Mixtral 8x7B is a decoder-only sparse mixture-of-experts language model with the same architecture as Mistral 7B, except that each layer's feed-forward block is a set of 8 experts of which a router selects 2 for each token and combines their outputs (Abstract; Section 1).
- Its 32 blocks have a width of 4096, a feed-forward hidden dimension of 14336, a head dimension of 128, 32 query heads and 8 key and value heads, a context length of 32768 tokens, a vocabulary of 32000, 8 experts and 2 active experts (Table 1).
- Every feed-forward sub-block is a mixture-of-experts layer, each expert is a SwiGLU block, and the gate is the softmax over the top-2 logits of a linear layer (Section 2.1).
- A token has access to 47 billion parameters, of which 13 billion act on it during inference (Abstract; Section 3).
- Mixtral matches or exceeds Llama 2 70B and GPT-3.5 on most of the benchmarks the report evaluates, with larger gains in mathematics, code generation and multilingual tasks (Section 3 and Section 3.1, Tables 2, 3 and 4).
- The routing analysis finds no obvious topic-driven pattern in the assignment of experts and reports that the router does exhibit some structured syntactic behavior, and that consecutive tokens are assigned the same expert more often than random assignment would give in the higher layers (Section 5, Table 5).
- Mixtral 8x7B – Instruct is trained by supervised fine-tuning followed by direct preference optimization and reaches 8.30 on MT-Bench (Section 4).

## Limits

- The report gives no number of pre-training tokens, no optimizer, no learning-rate schedule, no batch size, no training precision and no release date.
- It gives the parameter counts rounded, as 47 billion in all and 13 billion active (Abstract; Section 3).
- It does not state the placement of the normalization layers, the positional encoding, the residual connections or whether the input and output embeddings are tied; the configuration file gives the normalization type, the rotary base and the untied embeddings, but not the placement of the normalization layers or the residual connections, which are left empty.
- The routing analysis of Section 5 is on The Pile validation set at layers 0, 15 and 31 (Figure 7), and Figure 10 in the appendix gives a more complete view of the same expert frequencies for all layers and across datasets (Section 5, Figure 10).
- The benchmark comparison uses the authors' own evaluation pipeline, and differs from the Llama 2 paper's protocol on MBPP and TriviaQA (Section 3).