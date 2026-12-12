---
type: paper
title: "LaMDA: Language Models for Dialog Applications"
authors: ["Romal Thoppilan", "Daniel De Freitas", "Jamie Hall", "Noam Shazeer", "Apoorv Kulshreshtha", "Heng-Tze Cheng", "Alicia Jin", "Taylor Bos", "Leslie Baker", "Yu Du", "YaGuang Li", "Hongrae Lee", "Huaixiu Steven Zheng", "Amin Ghafouri", "Marcelo Menegali", "Yanping Huang", "Maxim Krikun", "Dmitry Lepikhin", "James Qin", "Dehao Chen", "Yuanzhong Xu", "Zhifeng Chen", "Adam Roberts", "Maarten Bosma", "Vincent Zhao", "Yanqi Zhou", "Chung-Ching Chang", "Igor Krivokon", "Will Rusch", "Marc Pickett", "Pranesh Srinivasan", "Laichee Man", "Kathleen Meier-Hellstern", "Meredith Ringel Morris", "Tulsee Doshi", "Renelito Delos Santos", "Toju Duke", "Johnny Soraker", "Ben Zevenbergen", "Vinodkumar Prabhakaran", "Mark Diaz", "Ben Hutchinson", "Kristen Olson", "Alejandra Molina", "Erin Hoffman-John", "Josh Lee", "Lora Aroyo", "Ravi Rajakumar", "Alena Butryna", "Matthew Lamm", "Viktoriya Kuzmina", "Joe Fenton", "Aaron Cohen", "Rachel Bernstein", "Ray Kurzweil", "Blaise Aguera-Arcas", "Claire Cui", "Marian Croak", "Ed Chi", "Quoc Le"]
year: 2022
venue: arXiv preprint
arxiv: "2201.08239"
summary: Introduces LaMDA, Google's family of Transformer dialog language models up to 137B parameters, pretrained on public dialog data and web text, and shows that fine-tuning improves safety and groundedness further than scaling alone.
review: draft
---

## What it shows

- LaMDA is a family of Transformer-based neural language models specialized for dialog, of 2B, 8B and 137B parameters, pretrained to predict the next token on 1.56T words of public dialog data and other public web documents, over 90% of it in English (Abstract; Sections 1 and 3; Appendix E).
- The largest model is a decoder-only Transformer of 64 layers, width 8192, feed-forward width 65536, 128 heads of key and value dimension 128, relative attention as in T5 and a gated-GELU activation (the paper's reference [93] is Shazeer 2020, which defines it); it was pretrained on 1024 TPU-v3 chips for about 57.7 days at 256K tokens per batch (Section 3; Appendix D, Table 27).
- LaMDA is built by two levels of fine-tuning on crowdworker-annotated data: discriminators for sensibleness, specificity, interestingness and safety that filter and re-rank candidate responses, and fine-tuning that lets the model call an external information retrieval system, calculator and translator; the model is defined as the one that incorporates all of them (Sections 6 and 7).
- Model scaling alone improves dialog quality and groundedness but improves safety little; fine-tuning with crowdworker-annotated data, less than 0.001% of the pretraining data, significantly improves all six foundation metrics, and the fine-tuned 137B model reaches 92.3% sensibleness and 73.2% groundedness (Sections 7 and 9; Appendix F, Table 28).

## Limits

- The paper is a description of one model family and its fine-tunings, not a peer-reviewed publication of results; the authors write that it "is not the final version of LaMDA" but "a recipe for generating 'LaMDAs'" (Section 9).
- The safety and groundedness metrics are defined by the paper's own safety objectives and crowdworker ratings, and the paper discusses their limits: the objectives were developed for a U.S. societal context and the rating scales are coarse (Section 9.3), and the crowdworker population may not reflect the user base (Section 9).
- The paper states no optimizer, learning-rate schedule, training precision, context length, vocabulary size beyond "32K tokens", normalization layers or dropout for its models, and it releases neither the weights nor the pretraining data.
