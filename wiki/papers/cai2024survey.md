---
type: paper
title: "A Survey on Mixture of Experts in Large Language Models"
authors: [Weilin Cai, Juyong Jiang, Fan Wang, Jing Tang, Sunghun Kim, Jiayi Huang]
year: 2024
venue: "arXiv preprint; published in IEEE Transactions on Knowledge and Data Engineering (TKDE), 2025"
arxiv: "2407.06204"
summary: A survey of mixture-of-experts methods in large language models, with a taxonomy of gating and expert designs and a table of the configurations of the models that use them, among which DBRX.
review: draft
---

## What it shows

- A taxonomy of mixture-of-experts methods in large language models: dense and sparse gating, token-choice and expert-choice routing, the auxiliary losses that balance the load, the size and number of experts, the frequency of mixture-of-experts layers, and the shared-expert design (Sections II to IV).
- Table II compares the configurations of selected mixture-of-experts models: activated and total parameters, activated and total experts, the hidden size, the feed-forward width, the width of an expert, the number of layers, the number of attention heads, the head dimension, the mixture-of-experts layers, the activation and the shared experts. Its row for DBRX gives 36B activated and 132B total parameters, 4 of 16 experts, a hidden size of 6144, a feed-forward width of 10752, experts of the same width, 40 layers, 48 heads of dimension 128, mixture-of-experts layers in every block, SwiGLU activations and no shared expert.
- Table III lists recent open-source models with their activated and total parameters, their developer and release month, their scores on MMLU, GSM8K, MATH and HumanEval, and the address of their weights; its row for DBRX Instruct gives 36B activated and 132B total parameters, Databricks, March 2024 and `databricks/dbrx-instruct`.
- Table III's row for Arctic Instruct gives 17B activated and 480B total parameters, Snowflake, April 2024 and the address `Snowflake/snowflake-arctic-instruct`; the paper names Arctic's architecture a Dense-MoE hybrid transformer, which it says overlaps communication with computation (Sections IV-B and V-B).
- It places DBRX, with Qwen1.5-MoE, among the models that adopt fine-grained expert segmentation, the division of the feed-forward width into more and smaller experts (Section IV).

## Limits

- It is a survey and not the report of any one model: its rows for DBRX are table entries, with no discussion of DBRX's training, its data, its positional encodings, its attention or its licence. The model that they describe is the one that Databricks' report [[databricks2024introducing]] introduces, and the released weights are those of the [[databricks2024dbrx|model card]].
- Its row for Arctic is a table entry too, and the paper gives no depth, width, feed-forward width, head count, vocabulary or context length for the model. The model that the row describes is [[Snowflake Arctic]], which Snowflake's announcement [[snowflake2024arctic]] introduces, and the released weights are those of the [[snowflake2024arcticcard|model card]].
- The tables give the models' configurations as the authors read them, not as the models' own configuration files state them; for DBRX they agree with the released `config.json` on every value that both give.
