---
type: paper
title: "The Falcon Series of Open Language Models"
authors: [Ebtesam Almazrouei, Hamza Alobeidli, Abdulaziz Alshamsi, Alessandro Cappelli, Ruxandra Cojocaru, Mérouane Debbah, Étienne Goffinet, Daniel Hesslow, Julien Launay, Quentin Malartic, Daniele Mazzotta, Badreddine Noune, Baptiste Pannier, Guilherme Penedo]
year: 2023
venue: "arXiv preprint"
arxiv: "2311.16867"
summary: The technical report of the Falcon series of causal decoder-only language models at 7, 40 and 180 billion parameters, with their data mixture, architecture, training infrastructure and evaluation.
review: draft
---

## What it shows

- The Falcon series is three causal decoder-only language models of 7, 40 and 180 billion parameters, trained on up to 4,096 A100 40GB GPUs, with Falcon-180B trained on 3,500 billion tokens (Abstract; Section 1).
- The architecture is based on PaLM, with multigroup attention (grouped-query attention with the number of key and value heads set to the tensor-parallel degree), rotary position embeddings, vanilla GeLU instead of a gated linear unit, parallel attention and MLP blocks, and no biases in the linear layers (Sections 4.3.1 to 4.3.4; Section 5.2).
- Falcon-40B and Falcon-180B use two separate layer norms, one for the attention block and one for the MLP, while Falcon-7B uses a single one; the input and output embeddings are tied (Section 5.2.1).
- Table 16 gives the shape and the pretraining hyperparameters of the three models: for Falcon-180B, 80 layers, a model width of 14,848, 232 query heads of dimension 64, 8 key and value heads, a 65,024-token vocabulary, a 2,048-token sequence length, a learning rate of 1.25e-4 with a cosine decay, a ramp-up over 4 billion tokens, a batch size of 2,048 and a weight decay of 0.1 (Section 5.2; Table 16).
- The pretraining mixture is predominantly RefinedWeb web data, with curated books, conversations, code and technical sources, in the proportions of Table 15, and the same mixture in percentages is used for the three models (Section 5.1; Table 15).
- Pretraining uses AdamW with a fixed weight decay of 0.1 and z-loss, at bfloat16 precision, without dropout (Sections 4.3.5, 5.2.2 and 5.3.4).
- The report documents the pretraining of the models and leaves downstream finetuning and alignment to future work (Section 1).

## Limits

- The report gives the label "180B" for the largest model and no exact parameter count.
- It gives the batch size as a number without a unit, and it gives no feed-forward width.
- It does not give a release date for the weights; the model card and the announcement of the release are on Hugging Face.
- The evaluation is of the pretrained models; the report states no theorem about them.
