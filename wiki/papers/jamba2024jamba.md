---
type: paper
title: "Jamba-1.5: Hybrid Transformer-Mamba Models at Scale"
authors: ["Jamba Team", "Barak Lenz", "Alan Arazi", "Amir Bergman", "Avshalom Manevich", "Barak Peleg", "Ben Aviram", "Chen Almagor", "Clara Fridman", "Dan Padnos", "Daniel Gissin", "Daniel Jannai", "Dor Muhlgay", "Dor Zimberg", "Edden M Gerber", "Elad Dolev", "Eran Krakovsky", "Erez Safahi", "Erez Schwartz", "Gal Cohen", "Gal Shachaf", "Haim Rozenblum", "Hofit Bata", "Ido Blass", "Inbal Magar", "Itay Dalmedigos", "Jhonathan Osin", "Julie Fadlon", "Maria Rozman", "Matan Danos", "Michael Gokhman", "Mor Zusman", "Naama Gidron", "Nir Ratner", "Noam Gat", "Noam Rozen", "Oded Fried", "Ohad Leshno", "Omer Antverg", "Omri Abend", "Opher Lieber", "Or Dagan", "Orit Cohavi", "Raz Alon", "Ro'i Belson", "Roi Cohen", "Rom Gilad", "Roman Glozman", "Shahar Lev", "Shaked Meirom", "Tal Delbari", "Tal Ness", "Tomer Asida", "Tom Ben Gal", "Tom Braude", "Uriya Pumerantz", "Yehoshua Cohen", "Yonatan Belinkov", "Yuval Globerson", "Yuval Peleg Levy", "Yoav Shoham"]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2408.12570"
url: "https://proceedings.iclr.cc/paper_files/paper/2025/hash/a9ed43fa31dc8b4a7d7a673d713dcb5f-Abstract-Conference.html"
summary: "The technical report of Jamba-1.5 Large and Mini, instruction-tuned hybrid Transformer-Mamba mixture-of-experts language models with 256K-token contexts."
review: draft
---

## What it shows

- Presents Jamba-1.5 Large, with 398B total and 94B active parameters, and Jamba-1.5 Mini, with 52B total and 12B active parameters, both instruction-tuned hybrid Transformer-Mamba mixture-of-experts models with an effective context of 256K tokens (Abstract, Section 1, Table 1).
- Jamba-1.5 Large has 9 blocks of 8 layers, an attention-to-Mamba ratio of 1:7, MoE on every other layer with 16 experts of which the top 2 act on each token, a hidden width of 8192, 64 attention query heads and 8 key-value heads (Section 2).
- Post-training is supervised fine-tuning on high-quality conversational, skill-specific and long-context data, much of it synthetic (Section 5.3).
- Introduces ExpertsInt8 quantization, which stores the MoE and MLP weights in INT8 and dequantizes them inside the fused MoE kernel, and releases the weights under the Jamba Open Model License (Section 3.1, Section 1).

## Limits

- The report does not give the number of pretraining tokens, the optimizer, the learning-rate schedule or the batch size of Jamba-1.5 Large.
- It describes the architecture by reference to the original Jamba paper and restates its main capacities, including the values that do not change for the larger model (8 layers per block, the 1:7 ratio, MoE every other layer with 16 experts and top 2).
- It is a technical report of the developers' own models and proves no theorem about them.
- The published version (ICLR 2025) is titled "Jamba: Hybrid Transformer-Mamba Language Models" and has a different author list, beginning Barak Lenz and Opher Lieber; this note records the arXiv version, whose title and authors are those above.
