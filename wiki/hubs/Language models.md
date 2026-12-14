---
type: hub
summary: "The language models that have been released, open-weight and closed, each with its architecture, its training and what its developer disclosed, so that any two can be compared part by part."
symbol: 'p_\theta(x_{t+1} \mid x_{1:t})'
---

Each entry below is a catalogue entry for one released model: its size, its attention, feed-forward and residual layers, its pretraining and post-training, each part linked to the entry of the component it uses. The numbers of an open-weight model are read from its published configuration file and its report. A closed model has only what its developer disclosed, and the rest stays empty. The [[catalogue]] shows them as a table in which any models can be set side by side.

## Before 2023

- [[BERT]] (trained-model) — Google's model, on Hugging Face as google-bert/bert-large-uncased, the bidirectional encoder of 2018.
- [[GPT-2]] (trained-model) — OpenAI's model, on Hugging Face as openai-community/gpt2-xl.
- [[T5]] (trained-model) — Google's model, on Hugging Face as google-t5/t5-11b, the encoder-decoder text-to-text transformer.
- [[GPT-3]] (trained-model) — OpenAI's 175-billion-parameter model of 2020, with weights not released.
- [[Gopher]] (trained-model) — DeepMind's 280-billion-parameter model of 2021, with weights not released.
- [[Chinchilla]] (trained-model) — DeepMind's compute-optimal 70-billion-parameter model of 2022, with weights not released.
- [[PaLM]] (trained-model) — Google's 540-billion-parameter model of 2022, with weights not released.
- [[OPT-175B]] (trained-model) — Meta's model, on Hugging Face as facebook/opt-66b (the largest checkpoint on request only).
- [[BLOOM]] (trained-model) — BigScience's model, on Hugging Face as bigscience/bloom.
- [[BLOOMZ]] (trained-model) — BigScience's BLOOM fine-tuned on prompts of many tasks, on Hugging Face as bigscience/bloomz.
- [[Pythia]] (trained-model) — EleutherAI's model, on Hugging Face as EleutherAI/pythia-12b, a suite of models with their training checkpoints.
- [[GPT-1]] (trained-model) — OpenAI's generatively pretrained transformer of 2018, the first of the series.
- [[RoBERTa]] (trained-model) — Meta's robustly optimized BERT of 2019, on Hugging Face as FacebookAI/roberta-large.
- [[ELECTRA]] (trained-model) — Google's encoder of 2020 pretrained by replaced-token detection.
- [[BART]] (trained-model) — Meta's denoising sequence-to-sequence model of 2019, on Hugging Face as facebook/bart-large.
- [[DeBERTa]] (trained-model) — Microsoft's encoder of 2020 with disentangled attention.
- [[GPT-J-6B]] (trained-model) — EleutherAI's model of 2021, on Hugging Face as EleutherAI/gpt-j-6b.
- [[GPT-NeoX-20B]] (trained-model) — EleutherAI's model of 2022, on Hugging Face as EleutherAI/gpt-neox-20b.
- [[Megatron-Turing NLG 530B]] (trained-model) — Microsoft and NVIDIA's 530-billion-parameter model of 2021, with weights not released.
- [[LaMDA]] (trained-model) — Google's dialogue model of 2022, with weights not released.
- [[Flan-T5]] (trained-model) — Google's instruction-tuned T5 of 2022, on Hugging Face as google/flan-t5-xxl.
- [[UL2]] (trained-model) — Google's 20-billion-parameter model of 2022 trained with a mixture of denoisers.
- [[Galactica]] (trained-model) — Meta's scientific language model of 2022, on Hugging Face as facebook/galactica-120b.
- [[GLM-130B]] (trained-model) — Tsinghua and Zhipu's bilingual 130-billion-parameter model of 2022.
- [[ELMo]] (trained-model) — AllenNLP's deep contextualized word representations from bidirectional LSTMs, 2018.
- [[XLNet]] (trained-model) — Google and CMU's permutation language model built on Transformer-XL, 2019.
- [[ALBERT]] (trained-model) — Google's lite BERT with factorized embeddings and parameters shared across layers, 2019.
- [[DistilBERT]] (trained-model) — Hugging Face's BERT distilled into half the layers, 2019.
- [[XLM-RoBERTa]] (trained-model) — Meta's multilingual RoBERTa trained on CommonCrawl in 100 languages, 2019.
- [[mT5]] (trained-model) — Google's multilingual T5, 2020.
- [[ByT5]] (trained-model) — Google's byte-level T5 that reads raw bytes without a tokenizer, 2021.
- [[GPT-Neo]] (trained-model) — EleutherAI's GPT-3-like models trained on the Pile, 2021.
- [[T0]] (trained-model) — BigScience's T5 fine-tuned on many prompted tasks, 2021.
- [[Codex]] (trained-model) — OpenAI's GPT model fine-tuned on code, 2021.
- [[InstructGPT]] (trained-model) — OpenAI's GPT-3 fine-tuned to follow instructions with human feedback, 2022.
- [[Switch Transformer]] (trained-model) — Google's sparse mixture-of-experts model with one expert per token, 2021.
- [[GLaM]] (trained-model) — Google's generalist mixture-of-experts language model, 2021.
- [[Jurassic-1]] (trained-model) — AI21 Labs' 178-billion-parameter model, 2021.

## Meta

- [[LLaMA]] (trained-model) — Meta's model of February 2023, the first of the series.
- [[Llama 2 70B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-2-70b-hf.
- [[Llama 3.1 405B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-3.1-405B.
- [[Llama 3.1 8B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-3.1-8B.
- [[Llama 4 Scout]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-4-Scout-17B-16E.
- [[Llama 4 Maverick]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-4-Maverick-17B-128E.
- [[Llama 2 7B]] (trained-model) — Meta's model, on Hugging Face as meta-llama/Llama-2-7b-hf.
- [[Llama 3 70B]] (trained-model) — Meta's model of April 2024, on Hugging Face as meta-llama/Meta-Llama-3-70B.
- [[Llama 3.2 1B]] (trained-model) — Meta's small model of September 2024, on Hugging Face as meta-llama/Llama-3.2-1B.
- [[Llama 3.3 70B]] (trained-model) — Meta's model of December 2024, on Hugging Face as meta-llama/Llama-3.3-70B-Instruct.
- [[Code Llama 34B]] (trained-model) — Meta's code model of 2023, on Hugging Face as meta-llama/CodeLlama-34b-hf.
- [[Llama 3 8B]] (trained-model) — the small Llama 3 model, 2024.
- [[Llama 3.1 70B]] (trained-model) — the middle Llama 3.1 model, 2024.
- [[Llama 3.2 3B]] (trained-model) — the small Llama 3.2 text model, 2024.
- [[Llama 3.2 11B Vision]] (trained-model) — the Llama 3.2 model that reads images, 2024.

## Mistral AI

- [[Mistral 7B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-7B-v0.1.
- [[Mixtral 8x7B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mixtral-8x7B-v0.1.
- [[Mixtral 8x22B]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mixtral-8x22B-v0.1.
- [[Mistral Small 3.1]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Small-3.1-24B-Instruct-2503.
- [[Mistral Large 3]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Large-3-675B-Instruct-2512.
- [[Mistral Small 4]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Small-4-119B-2603.
- [[Mistral Medium 3.5]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Medium-3.5-128B.
- [[Mistral Large 4]] (trained-model) — Mistral AI's model, on Hugging Face as mistralai/Mistral-Large-4-1T-A52B.
- [[Mistral NeMo 12B]] (trained-model) — Mistral AI and NVIDIA's model of July 2024, on Hugging Face as mistralai/Mistral-Nemo-Base-2407.
- [[Codestral 22B]] (trained-model) — Mistral AI's code model of May 2024.
- [[Ministral 8B]] (trained-model) — Mistral AI's small model of October 2024.
- [[Magistral Small]] (trained-model) — Mistral AI's reasoning model of June 2025, trained with reinforcement learning.
- [[Mistral Large 2]] (trained-model) — Mistral AI's large dense model, 2024.
- [[Mathstral]] (trained-model) — Mistral AI's model for mathematics, 2024.
- [[Devstral]] (trained-model) — Mistral AI's model for software engineering agents, 2025.
- [[Pixtral 12B]] (trained-model) — Mistral AI's model that reads images, 2024.

## DeepSeek

- [[DeepSeekMoE 16B]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/deepseek-moe-16b-base.
- [[DeepSeek-V2]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V2.
- [[DeepSeek-V2-Lite]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V2-Lite.
- [[DeepSeek-V3]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.
- [[DeepSeek-R1]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-R1.
- [[DeepSeek-V3.1]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.1.
- [[DeepSeek-V3.2]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V3.2.
- [[DeepSeek-V4-Pro]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V4-Pro.
- [[DeepSeek-V4-Flash]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V4-Flash.
- [[DeepSeek-V4.1-Flash]] (trained-model) — DeepSeek's model, on Hugging Face as deepseek-ai/DeepSeek-V4.1-Flash.
- [[DeepSeek LLM 67B]] (trained-model) — DeepSeek's first dense model, of January 2024, on Hugging Face as deepseek-ai/deepseek-llm-67b-base.
- [[DeepSeek-Coder 33B]] (trained-model) — DeepSeek's code model of November 2023.
- [[DeepSeek-Coder-V2]] (trained-model) — DeepSeek's mixture-of-experts code model of June 2024.
- [[DeepSeekMath 7B]] (trained-model) — DeepSeek's mathematics model of February 2024, the paper that introduced GRPO.
- [[DeepSeek-Prover-V2]] (trained-model) — DeepSeek's theorem prover for Lean 4 of April 2025.
- [[DeepSeek-R1-Zero]] (trained-model) — DeepSeek-V3 trained with reinforcement learning alone, without supervised fine-tuning, 2025.
- [[DeepSeek-R1-Distill-Qwen-32B]] (trained-model) — a Qwen model fine-tuned on the reasoning traces of DeepSeek-R1, 2025.
- [[DeepSeek-VL2]] (trained-model) — DeepSeek's mixture-of-experts vision-language model, 2024.
- [[Janus-Pro]] (trained-model) — DeepSeek's model that both reads and generates images, 2025.

## Qwen

- [[Qwen2.5-72B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-72B.
- [[Qwen2.5-7B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen2.5-7B.
- [[Qwen3-235B-A22B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-235B-A22B.
- [[Qwen3-30B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-30B-A3B.
- [[Qwen3-32B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-32B.
- [[Qwen3-8B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-8B.
- [[Qwen3-Next-80B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3-Next-80B-A3B-Instruct.
- [[Qwen3.5-397B-A17B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-397B-A17B.
- [[Qwen3.5-27B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.5-27B.
- [[Qwen3.6-35B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.6-35B-A3B.
- [[Qwen3.8-2.4T-A95B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.8-2.4T-A95B.
- [[Qwen3.8-27B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen3.8-27B.
- [[Qwen4-35B-A3B]] (trained-model) — Alibaba's Qwen team's model, on Hugging Face as Qwen/Qwen4-35B-A3B.
- [[Qwen-7B]] (trained-model) — Alibaba's first open model, of August 2023.
- [[Qwen1.5-110B]] (trained-model) — Alibaba's largest dense Qwen1.5 model, of April 2024.
- [[Qwen2-72B]] (trained-model) — Alibaba's model of June 2024, on Hugging Face as Qwen/Qwen2-72B.
- [[Qwen2-57B-A14B]] (trained-model) — Alibaba's first mixture-of-experts Qwen2 model, of June 2024.
- [[Qwen2.5-Coder-32B]] (trained-model) — Alibaba's code model of November 2024, on Hugging Face as Qwen/Qwen2.5-Coder-32B.
- [[QwQ-32B]] (trained-model) — Alibaba's reasoning model of March 2025, on Hugging Face as Qwen/QwQ-32B.
- [[Qwen3-Coder-480B-A35B]] (trained-model) — Alibaba's mixture-of-experts code model of July 2025.
- [[Qwen1.5-72B]] (trained-model) — the largest dense Qwen1.5 model, 2024.
- [[Qwen2.5-Math-72B]] (trained-model) — the Qwen2.5 model trained further on mathematics, 2024.
- [[Qwen2.5-VL-72B]] (trained-model) — the Qwen2.5 model that reads images and video, 2025.
- [[Qwen2.5-Omni-7B]] (trained-model) — the Qwen model that reads and speaks text, images, audio and video, 2025.

## Google Gemma

- [[Gemma 7B]] (trained-model) — Google's model, on Hugging Face as google/gemma-7b.
- [[Gemma 2 27B]] (trained-model) — Google's model, on Hugging Face as google/gemma-2-27b.
- [[Gemma 3 27B]] (trained-model) — Google's model, on Hugging Face as google/gemma-3-27b-pt.
- [[Gemma 3n E4B]] (trained-model) — Google's model, on Hugging Face as google/gemma-3n-E4B.
- [[Gemma 4 31B]] (trained-model) — Google's model, on Hugging Face as google/gemma-4-31B.
- [[Gemma 4 26B A4B]] (trained-model) — Google's model, on Hugging Face as google/gemma-4-26B-A4B.
- [[RecurrentGemma 9B]] (trained-model) — Google's model, on Hugging Face as google/recurrentgemma-9b.
- [[Gemma 2 9B]] (trained-model) — Google's model of June 2024, on Hugging Face as google/gemma-2-9b.
- [[Gemma 3 1B]] (trained-model) — Google's smallest Gemma 3 model, of March 2025, on Hugging Face as google/gemma-3-1b-pt.
- [[CodeGemma 7B]] (trained-model) — Google's code model of April 2024.
- [[Gemma 2B]] (trained-model) — the small first-generation Gemma model, 2024.
- [[Gemma 2 2B]] (trained-model) — the smallest Gemma 2 model, 2024.
- [[Gemma 3 4B]] (trained-model) — the small Gemma 3 model that reads images, 2025.
- [[Gemma 3 12B]] (trained-model) — the middle Gemma 3 model, 2025.
- [[RecurrentGemma 2B]] (trained-model) — the Gemma model built on the Griffin recurrence, 2024.
- [[PaliGemma]] (trained-model) — Google's vision-language model built on Gemma and SigLIP, 2024.

## Moonshot AI, Zhipu and MiniMax

- [[Moonlight-16B-A3B]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Moonlight-16B-A3B.
- [[Kimi K2]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K2-Instruct.
- [[Kimi Linear 48B-A3B]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-Linear-48B-A3B-Instruct.
- [[Kimi K2.5]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K2.5.
- [[Kimi K2.6]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K2.6.
- [[Kimi K3]] (trained-model) — Moonshot AI's model, on Hugging Face as moonshotai/Kimi-K3.
- [[GLM-4.5]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.5.
- [[GLM-4.5-Air]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.5-Air.
- [[GLM-4.7]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-4.7.
- [[GLM-5]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-5.
- [[GLM-5.3]] (trained-model) — Zhipu AI's model, on Hugging Face as zai-org/GLM-5.3.
- [[MiniMax-Text-01]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-Text-01.
- [[MiniMax-M1]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M1-80k.
- [[MiniMax-M2]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M2.
- [[MiniMax-M3]] (trained-model) — MiniMax's model, on Hugging Face as MiniMaxAI/MiniMax-M3.

## Other open-weight models

- [[gpt-oss-120b]] (trained-model) — OpenAI's model, on Hugging Face as openai/gpt-oss-120b.
- [[gpt-oss-20b]] (trained-model) — OpenAI's model, on Hugging Face as openai/gpt-oss-20b.
- [[Grok-1]] (trained-model) — xAI's model, on Hugging Face as xai-org/grok-1.
- [[OLMo 2 32B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMo-2-0325-32B.
- [[OLMoE-1B-7B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/OLMoE-1B-7B-0125.
- [[Olmo 3 32B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Olmo-3-1125-32B.
- [[Olmo Hybrid 7B]] (trained-model) — the Allen Institute for AI's model, on Hugging Face as allenai/Olmo-Hybrid-7B.
- [[Tulu 3 70B]] (trained-model) — the Allen Institute for AI's Tülu 3, a post-trained Llama 3.1 70B, on Hugging Face as allenai/Llama-3.1-Tulu-3-70B.
- [[Phi-4]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/phi-4.
- [[Phi-3.5-MoE]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/Phi-3.5-MoE-instruct.
- [[BitNet b1.58 2B4T]] (trained-model) — Microsoft's model, on Hugging Face as microsoft/bitnet-b1.58-2B-4T.
- [[Nemotron-4 340B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/Nemotron-4-340B-Base.
- [[Nemotron 3 Nano 30B-A3B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3-Nano-30B-A3B-BF16.
- [[Nemotron 3 Super 120B-A12B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3-Super-120B-A12B-BF16.
- [[Nemotron 3 Ultra 550B-A55B]] (trained-model) — NVIDIA's model, on Hugging Face as nvidia/NVIDIA-Nemotron-3-Ultra-550B-A55B-BF16.
- [[Granite 4.0-H-Small]] (trained-model) — IBM's model, on Hugging Face as ibm-granite/granite-4.0-h-small.
- [[Hunyuan-Large]] (trained-model) — Tencent's model, on Hugging Face as tencent/Tencent-Hunyuan-Large.
- [[Hunyuan-A13B]] (trained-model) — Tencent's model, on Hugging Face as tencent/Hunyuan-A13B-Instruct.
- [[ERNIE 4.5 300B-A47B]] (trained-model) — Baidu's model, on Hugging Face as baidu/ERNIE-4.5-300B-A47B-PT.
- [[MiMo-7B]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-7B-RL.
- [[MiMo-V2-Flash]] (trained-model) — Xiaomi's model, on Hugging Face as XiaomiMiMo/MiMo-V2-Flash.
- [[Step-3.5-Flash]] (trained-model) — StepFun's model, on Hugging Face as stepfun-ai/Step-3.5-Flash.
- [[Ling-1T]] (trained-model) — Ant Group's inclusionAI's model, on Hugging Face as inclusionAI/Ling-1T.
- [[Falcon-H1-34B]] (trained-model) — the Technology Innovation Institute's model, on Hugging Face as tiiuae/Falcon-H1-34B-Instruct.
- [[Jamba 1.5 Large]] (trained-model) — AI21 Labs's model, on Hugging Face as ai21labs/AI21-Jamba-Large-1.5.
- [[Command A]] (trained-model) — Cohere's model, on Hugging Face as CohereLabs/c4ai-command-a-03-2025.
- [[SmolLM3-3B]] (trained-model) — Hugging Face's model, on Hugging Face as HuggingFaceTB/SmolLM3-3B.
- [[Apertus 70B]] (trained-model) — the Swiss AI Initiative's model, on Hugging Face as swiss-ai/Apertus-70B-2509.
- [[LFM2-8B-A1B]] (trained-model) — Liquid AI's model, on Hugging Face as LiquidAI/LFM2-8B-A1B.
- [[Falcon 180B]] (trained-model) — TII's model of September 2023, on Hugging Face as tiiuae/falcon-180B.
- [[Falcon 40B]] (trained-model) — TII's model of May 2023, on Hugging Face as tiiuae/falcon-40b.
- [[MPT-7B]] (trained-model) — MosaicML's model of May 2023, on Hugging Face as mosaicml/mpt-7b.
- [[Yi-34B]] (trained-model) — 01.AI's model of November 2023, on Hugging Face as 01-ai/Yi-34B.
- [[InternLM2 20B]] (trained-model) — Shanghai AI Laboratory's model of January 2024.
- [[Baichuan 2 13B]] (trained-model) — Baichuan's bilingual model of September 2023.
- [[DBRX]] (trained-model) — Databricks' mixture-of-experts model of March 2024, on Hugging Face as databricks/dbrx-base.
- [[Snowflake Arctic]] (trained-model) — Snowflake's dense-and-mixture-of-experts hybrid model of April 2024.
- [[Jamba]] (trained-model) — AI21 Labs' first hybrid of Mamba and attention layers, of March 2024, on Hugging Face as ai21labs/Jamba-v0.1.
- [[Zamba2-7B]] (trained-model) — Zyphra's hybrid of Mamba-2 and shared attention blocks, of October 2024.
- [[OLMo 7B]] (trained-model) — AI2's first fully open model, of February 2024, on Hugging Face as allenai/OLMo-7B.
- [[StarCoder2-15B]] (trained-model) — BigCode's code model of February 2024, on Hugging Face as bigcode/starcoder2-15b.
- [[StarCoder]] (trained-model) — BigCode's 15.5-billion-parameter code model of May 2023.
- [[TinyLlama]] (trained-model) — a 1.1-billion-parameter model of 2024 trained on about three trillion tokens.
- [[SmolLM2-1.7B]] (trained-model) — Hugging Face's small model of November 2024.
- [[MiniCPM-2B]] (trained-model) — OpenBMB's small model of 2024, the paper that introduced the warmup-stable-decay schedule.
- [[GLM-4-9B]] (trained-model) — Zhipu's open model of June 2024.
- [[Command R Plus]] (trained-model) — Cohere's model of April 2024, with weights released for research.
- [[Nemotron-H-56B]] (trained-model) — NVIDIA's hybrid of Mamba-2 and attention layers, of April 2025.
- [[Seed-OSS-36B]] (trained-model) — ByteDance's open model of August 2025.
- [[dots.llm1]] (trained-model) — rednote's mixture-of-experts model of June 2025.
- [[Falcon Mamba 7B]] (trained-model) — the Technology Innovation Institute's attention-free Mamba model, 2024.
- [[Command R]] (trained-model) — Cohere's model for retrieval and tool use, 2024.
- [[Aya 23]] (trained-model) — Cohere's multilingual model for 23 languages, 2024.
- [[ChatGLM-6B]] (trained-model) — Zhipu AI and Tsinghua University's bilingual chat model, 2023.
- [[Granite 3.0 8B]] (trained-model) — IBM's open model for enterprise use, 2024.
- [[Zephyr 7B]] (trained-model) — Hugging Face's Mistral 7B aligned with direct preference optimization, 2023.
- [[Vicuna-13B]] (trained-model) — LMSYS's LLaMA fine-tuned on shared conversations, 2023.
- [[Alpaca 7B]] (trained-model) — Stanford's LLaMA fine-tuned on instructions generated by a larger model, 2023.
- [[Mamba-2.8B]] (trained-model) — the largest Mamba language model of the original paper, 2023.

## Microsoft Phi

- [[Phi-1]] (trained-model) — Microsoft's 1.3-billion-parameter code model of 2023, trained on textbook-quality data.
- [[Phi-2]] (trained-model) — Microsoft's 2.7-billion-parameter model of December 2023, on Hugging Face as microsoft/phi-2.
- [[Phi-3-mini]] (trained-model) — Microsoft's 3.8-billion-parameter model of April 2024.
- [[Phi-4-mini]] (trained-model) — Microsoft's small model of February 2025.
- [[Phi-1.5]] (trained-model) — Microsoft's small model trained mostly on synthetic text, 2023.
- [[Phi-3-medium]] (trained-model) — Microsoft's 14-billion-parameter Phi-3 model, 2024.
- [[Phi-4-reasoning]] (trained-model) — Phi-4 fine-tuned to reason, 2025.

## Closed models

- [[GPT-4]] (trained-model) — OpenAI's model of March 2023, with a technical report and weights not released.
- [[GPT-4o]] (trained-model) — OpenAI's natively multimodal model of May 2024.
- [[OpenAI o1]] (trained-model) — OpenAI's first reasoning model, trained with reinforcement learning to think before it answers.
- [[OpenAI o3]] (trained-model) — OpenAI's reasoning model that followed o1.
- [[GPT-4.1]] (trained-model) — OpenAI's model of April 2025 with a context of a million tokens.
- [[GPT-5]] (trained-model) — OpenAI's model of August 2025, with its system card.
- [[Claude 3 Opus]] (trained-model) — Anthropic's largest model of the Claude 3 family of March 2024.
- [[Claude 3.5 Sonnet]] (trained-model) — Anthropic's model of June 2024.
- [[Claude 3.7 Sonnet]] (trained-model) — Anthropic's first model with extended thinking, of February 2025.
- [[Claude Opus 4]] (trained-model) — Anthropic's model of May 2025, with its system card.
- [[Claude Sonnet 4.5]] (trained-model) — Anthropic's model of September 2025, with its system card.
- [[Claude Opus 4.5]] (trained-model) — Anthropic's model of November 2025, with its system card.
- [[Claude Opus 5.5]] (trained-model) — Anthropic's model of the Claude 5 family, with its system card.
- [[Gemini 1.5 Pro]] (trained-model) — Google's mixture-of-experts model with a context of a million tokens, of February 2024.
- [[Gemini 2.5 Pro]] (trained-model) — Google's reasoning model of March 2025.
- [[Gemini 3 Pro]] (trained-model) — Google's model of November 2025.
- [[Grok 4]] (trained-model) — xAI's model of July 2025.
- [[GPT-3.5 Turbo]] (trained-model) — OpenAI's model behind ChatGPT in 2023.
- [[GPT-4 Turbo]] (trained-model) — OpenAI's model of November 2023 with a context of 128 thousand tokens.
- [[GPT-4.5]] (trained-model) — OpenAI's model of February 2025.
- [[OpenAI o4-mini]] (trained-model) — OpenAI's small reasoning model of April 2025.
- [[Claude 2]] (trained-model) — Anthropic's model of July 2023.
- [[Claude 3 Haiku]] (trained-model) — Anthropic's smallest Claude 3 model, of March 2024.
- [[Claude 3.5 Haiku]] (trained-model) — Anthropic's small model of October 2024.
- [[Claude Sonnet 4]] (trained-model) — Anthropic's model of May 2025, released with Claude Opus 4.
- [[Claude Opus 4.1]] (trained-model) — Anthropic's model of August 2025.
- [[Claude Haiku 4.5]] (trained-model) — Anthropic's small model of October 2025.
- [[PaLM 2]] (trained-model) — Google's model of May 2023.
- [[Gemini 1.0 Ultra]] (trained-model) — Google's largest model of the first Gemini generation, of December 2023.
- [[Gemini 2.0 Flash]] (trained-model) — Google's model of December 2024.
- [[Gemini 2.5 Flash]] (trained-model) — Google's hybrid reasoning model of 2025.
- [[Grok 3]] (trained-model) — xAI's model of February 2025.
- [[o1]] (trained-model) — OpenAI's first reasoning model that thinks in a hidden chain of thought, 2024.
- [[o1-mini]] (trained-model) — the small o1 model, 2024.
- [[o3]] (trained-model) — OpenAI's reasoning model of 2025.
- [[o3-mini]] (trained-model) — the small o3 model, 2025.
