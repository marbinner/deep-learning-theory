---
type: paper
title: "Model Card for Ministral-8B-Instruct-2410"
authors: [Mistral AI]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Ministral-8B-Instruct-2410
aliases: ["Ministral 8B Instruct model card", "Ministral-8B-Instruct-2410 card"]
summary: "The model card of the released Ministral 8B Instruct weights: the architecture table, the 128k context with interleaved sliding-window attention, the Mistral Research License and the benchmark scores."
review: draft
---

## What it shows

- Introduces les Ministraux, Ministral 3B and Ministral 8B, "two new state-of-the-art models for local intelligence, on-device computing, and at-the-edge use cases", and says that Ministral-8B-Instruct-2410 is an instruct fine-tuned model released under the Mistral Research License.
- Lists its key features: the Mistral Research License, a 128k context window trained with interleaved sliding-window attention, a large proportion of multilingual and code data, support for function calling, and a vocabulary of 131k tokens with the V3-Tekken tokenizer.
- Gives the architecture in a table: dense Transformer, 8,019,808,256 parameters, 36 layers, 32 heads, dimension 4096, 8 KV heads (grouped-query attention), hidden dim 12288, head dim 128, vocabulary 131,072, context length 128k, and the attention pattern "Ragged (128k,32k,32k,32k)".
- Reports benchmark scores for the base models (against Mistral 7B, Llama 3.1 8B, [[Gemma 2 2B]], [[Llama 3.2 3B]] and Ministral 3B) and for the instruct models (against Mistral 7B, Llama 3.1 8B, Gemma 2 9B, Gemma 2 2B, [[Llama 3.2 3B]] and Ministral 3B), including 65.0 on MMLU for the base model, 70.0 on MBPP pass@1 for the instruct model and 8.3 on MTBench for the instruct model.

## Limits

- The card gives no pretraining data beyond "a large proportion of multilingual and code data", no number of training tokens, no optimizer, no learning-rate schedule, no batch size and no precision of training; the weights' `config.json` records `torch_dtype` bfloat16, while the `params.json` of the same weights names no dtype.
- It gives no post-training recipe beyond "instruct fine-tuned", and no base-checkpoint of its own. It says nothing about the availability of the two models, which only the announcement [[Ministraux announcement|Un Ministral, des Ministraux]] covers: both models are available through the API, and the weights of the Instruct variant are for research use.
- The attention pattern line reads "Ragged (128k,32k,32k,32k)" without saying what "ragged" means; the configuration file of the released weights, `params.json`, gives the window of each of the four layer groups, `[null, 32768, 32768, 32768]`, under the key `_sliding_window` it carried at the release, renamed `sliding_window` on 2024-11-15.
