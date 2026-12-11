---
type: paper
title: "Dataset Card for HH-RLHF"
authors: [Anthropic]
year: 2022
venue: "Hugging Face dataset card"
url: https://huggingface.co/datasets/Anthropic/hh-rlhf
summary: The card of the released HH-RLHF repository, with the four preference subsets, their train and test splits, the licence, and the red-team subset that is not preference data.
review: draft
---

## What it shows

- The repository holds human preference data on helpfulness and harmlessness from [[bai2022training]], and red-teaming dialogues from Anthropic's red-teaming paper.
- Each line of the preference files is a pair of texts, one `chosen` and one `rejected`.
- The helpfulness preference data are grouped into train and test splits in three tranches, from the base models, by rejection sampling, and during the iterated "online" process; the harmlessness preference data are collected only for the base models.
- The preference subsets are `helpful-base`, `helpful-online`, `helpful-rejection-sampled` and `harmless-base`, each with a `train.jsonl.gz` and a `test.jsonl.gz`; the red-team subset `red-team-attempts` is a single file and the card says it is not meant for preference modelling.
- The licence is MIT.

## Limits

- The card gives no number of examples; the row counts of the eight preference files are what the release holds, and they are not the counts that the paper reports for the collection.
- The card gives no date, no crowdworker population and no collection protocol; those are in the paper.
- The card's red-team data come from a different paper and are not part of the preference dataset this card describes first.
