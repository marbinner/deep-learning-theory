---
type: paper
title: "Introducing Qwen1.5"
aliases: ["Qwen1.5 announcement"]
authors: [Qwen Team]
year: 2024
venue: "Qwen blog"
url: "https://qwenlm.github.io/blog/qwen1.5/"
summary: Announces the Qwen1.5 series on 4 February 2024 — the beta version of Qwen2 — with its base and chat models, its uniform 32,768-token context, its multilingual results and its base-model and chat evaluations.
review: draft
---

## What it shows

- Qwen1.5 is the next iteration of the Qwen series, released as base and chat models across the sizes 0.5B, 1.8B, 4B, 7B, 14B, 32B, 72B and 110B, together with an MoE model and with quantized models in GPTQ, AWQ and GGUF.
- The code of Qwen1.5 is merged into Hugging Face transformers, so that the models load with `transformers>=4.37.0` and without `trust_remote_code`.
- All models of the series uniformly support a context length of up to 32768 tokens.
- Qwen1.5-72B scores 77.5 on MMLU, 84.1 on C-Eval, 79.5 on GSM8K, 34.1 on MATH, 41.5 on HumanEval, 53.4 on MBPP, 65.5 on BBH and 83.5 on CMMLU, and the announcement says that it outperforms Llama2-70B across all benchmarks.
- Qwen1.5-72B-Chat is what the announcement calls the largest open-source Qwen1.5 model, and it says that this model surpasses Claude-2.1, GPT-3.5-Turbo-0613, Mixtral-8x7b-instruct and TULU 2 DPO 70B, and is on par with Mistral Medium, on MT-Bench and AlpacaEval 2.0.
- The announcement says that the alignment of the latest Qwen series uses direct policy optimization and proximal policy optimization; it says nothing of the pretraining data of the 72B model or of supervised finetuning, which the card of `Qwen/Qwen1.5-72B-Chat` states in its Training details.
- The release is dated 4 February 2024.

## Limits

- The post gives no architecture numbers and no parameter count beyond the names of the models, and no number of pretraining tokens.
- It gives no optimizer, learning-rate schedule, batch size or training precision, and no description of the pretraining data.
- It says the post-training of the chat models uses direct policy optimization and proximal policy optimization, without giving the recipe in detail; it does not say what the post-training of the 72B chat model was, and the card of that model names supervised finetuning and direct preference optimization in its Training details.
- It reports benchmark scores and the team's comparison with other models; it contains no theorem about the models.