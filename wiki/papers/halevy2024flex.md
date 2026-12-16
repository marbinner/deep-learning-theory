---
type: paper
title: "\"Flex Tape Can't Fix That\": Bias and Misinformation in Edited Language Models"
authors: [Karina Halevy, Anna Sotnikova, Badr AlKhamissi, Syrielle Montariol, Antoine Bosselut]
year: 2024
venue: "Proceedings of the 2024 Conference on Empirical Methods in Natural Language Processing (EMNLP 2024)"
arxiv: "2403.00180"
summary: "Builds Seesaw-cf and finds that weight editing of one biographical property changes confidence about unrelated properties and amplifies demographic bias across five language models."
review: draft
---

## What it shows

- Defines Seesaw-cf, 3,516 edits of biographical facts about human subjects across five properties (field of work, country of citizenship, gender, place of birth and native language), with 734,620 cloze prompts and 27,010 open-ended prompts.
- Measures cross-subject effects of an edit on the same property for other subjects, stratified by race, geographic origin and gender; finds that edited models become less confident in the correct attributes of certain groups, in particular Asian and African subjects, and that the effect varies with editing method and model.
- Measures cross-property effects on another property of the same edited subject; for MEMIT across GPT-J, Llama 2, Llama 2-chat, Mistral and Mistral-instruct, reports mean changes in accuracy of predicting the second property of minus 0.05, minus 0.17, minus 0.01, minus 0.17 and minus 0.16 (Table 4), with field of work particularly affected after editing birth, gender or citizenship.
- Reports that open-ended descriptions generated after edits show more sexism after gender edits and more xenophobia, racism, classism and religious injection after citizenship edits, as rated by human annotators on 252 examples.

## Limits

The subjects are mostly from CounterFact and therefore mostly white men before balancing; edits are in English and gender analysis excludes non-binary people. The edits include synthetic counterfactuals, especially for birthplace. The paper measures the unintended changes of FT, MEND and MEMIT on GPT-J, and of MEMIT on the five models it tests, and does not give a condition that separates which unrelated associations will be affected.
