---
type: paper
title: "Using DeepSpeed and Megatron to Train Megatron-Turing NLG 530B, the World’s Largest and Most Powerful Generative Language Model"
authors: [Ali Alvi, Paresh Kharya]
year: 2021
venue: "Microsoft Research Blog"
aliases: [MT-NLG announcement]
url: https://www.microsoft.com/en-us/research/blog/using-deepspeed-and-megatron-to-train-megatron-turing-nlg-530b-the-worlds-largest-and-most-powerful-generative-language-model/
summary: Announces Megatron-Turing NLG 530B on 11 October 2021 and summarizes its 105-layer architecture, its 339-billion-token corpus and its zero-, one- and few-shot results.
review: draft
---

## What it shows

- The post introduces Megatron-Turing Natural Language Generation (MT-NLG), a joint Microsoft and NVIDIA model with 530 billion parameters, and calls it the largest monolithic transformer language model trained at the time.
- It gives the model as a 105-layer transformer decoder with a hidden dimension of 20,480 and 128 attention heads, a sequence length of 2,048 and a global batch size of 1,920.
- It describes the training corpus as 15 datasets totalling 339 billion tokens, blended by sampling weights, on which the model is trained for 270 billion tokens.
- It reports zero-, one- and few-shot results on LAMBADA, BoolQ, RACE-h, PiQA, HellaSwag, WinoGrande, ANLI-R2, HANS and WiC, and describes the model's social biases.
- The page gives its publication date as 11 October 2021.

## Limits

- The post is an announcement that summarizes the technical report; it does not give a feed-forward width, activation, normalization, positional encoding, tokenizer or any post-training.
- It publishes no weights, licence or configuration file.
