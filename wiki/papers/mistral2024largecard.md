---
type: paper
title: "Model Card for Mistral-Large-Instruct-2407"
authors: [Mistral AI]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Mistral-Large-Instruct-2407
aliases: ["Mistral Large 2 model card", "Mistral-Large-Instruct-2407 card"]
summary: "The model card of the released Mistral Large 2 instruct weights: a dense model of 123 billion parameters with a 128k-token context, the Mistral Research License and the benchmark scores."
review: draft
---

## What it shows

- "Mistral-Large-Instruct-2407 is an advanced dense Large Language Model (LLM) of 123B parameters with state-of-the-art reasoning, knowledge and coding capabilities", and the card sends the reader to the release blog post for more detail ("Model Card for Mistral-Large-Instruct-2407").
- Its key features are that it is multilingual by design, with dozens of languages including English, French, German, Spanish, Italian, Chinese, Japanese, Korean, Portuguese, Dutch and Polish; proficient in coding, on 80+ coding languages such as Python, Java, C, C++, Javascript and Bash, and on more specific ones such as Swift and Fortran; agentic, with native function calling and JSON outputting; strong at mathematical and reasoning tasks; released under the Mistral Research License, "Allows usage and modification for research and non-commercial usages"; and of large context, "A large 128k context window" ("Key features").
- It reports 84.0% on MMLU for the base pretrained model, 8.63 on MT Bench, 56.3 on Wild Bench and 73.2 on Arena Hard for the instruct model, 92% on HumanEval, 87% on HumanEval Plus, 80% on MBPP Base and 69% on MBPP Plus, 93% on GSM8K, and 70% on Math Instruct with 0-shot and no chain of thought and 71.5% with it ("Metrics").
- The weights are used with `mistral_inference`, from the files `params.json`, `consolidated-*.safetensors` and `tokenizer.model.v3`, or with `transformers`; the card notes that the model needs "a node with several GPUs (more than 300GB cumulated vRAM)" ("Usage", "Mistral Inference").
- The card's limitations say that the model "does not have any moderation mechanisms" ("Limitations").

## Limits

- The card gives no depth, width, feed-forward width, head counts, vocabulary, activation, normalization or position encoding, and no number of training tokens, optimizer, schedule, batch size, training precision or pretraining data beyond the languages and the coding languages. The architectural numbers are read from the configuration file of the repository, which the card's own download snippet names (`params.json`).
- It says nothing of the post-training recipe beyond calling the released checkpoint an instruct model.
- The repository is gated: its files are served only to a reader who accepts the Mistral Research License, so the card was read from the Internet Archive's copy of the page as it stood on 24 July 2024.
