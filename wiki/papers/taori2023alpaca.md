---
type: paper
title: "Alpaca: A Strong, Replicable Instruction-Following Model"
authors: [Rohan Taori, Ishaan Gulrajani, Tianyi Zhang, Yann Dubois, Xuechen Li, Carlos Guestrin, Percy Liang, Tatsunori Hashimoto]
year: 2023
venue: "Stanford Center for Research on Foundation Models"
url: "https://crfm.stanford.edu/2023/03/13/alpaca.html"
aliases: ["Taori et al. 2023"]
summary: Announces Alpaca 7B, a LLaMA 7B model fine-tuned on 52 thousand instruction-following demonstrations generated in the style of self-instruct with text-davinci-003, and releases the demonstrations.
review: draft
---

## What it shows

- Introduces Alpaca 7B, a model fine-tuned from Meta's LLaMA 7B on 52K instruction-following demonstrations generated in the style of self-instruct using OpenAI's text-davinci-003 (published 13 March 2023).
- Describes the data generation: it starts from the 175 human-written instruction-output pairs of the self-instruct seed set, prompts text-davinci-003 with them as in-context examples, and simplifies the self-instruct pipeline, producing 52K unique instructions with their outputs for less than $500 of OpenAI API use.
- Releases the 52K demonstrations, the data-generation code and the fine-tuning code, and reports a blind pairwise human comparison on the self-instruct evaluation set in which Alpaca wins 90 of 179 comparisons against text-davinci-003.
- States that Alpaca is intended for academic research only and that commercial use is prohibited, because it is based on LLaMA and its instruction data is based on text-davinci-003.

## Limits

The post is an announcement and not a peer-reviewed paper: it gives no architecture beyond the LLaMA 7B base model, no training hyperparameters, and no evaluation beyond the human comparison by the five student authors on one evaluation set. It says the model weights were not released at the time of writing, and the public demo was later disabled. The post reports the size of the data as 52K, rounded; the dataset card gives the exact row count.
