---
type: paper
title: "Aya Model: An Instruction Finetuned Open-Access Multilingual Language Model"
authors: ["Ahmet Üstün", "Viraat Aryabumi", "Zheng-Xin Yong", "Wei-Yin Ko", "Daniel D'souza", "Gbemileke Onilude", "Neel Bhandari", "Shivalika Singh", "Hui-Lee Ooi", "Amr Kayid", "Freddie Vargus", "Phil Blunsom", "Shayne Longpre", "Niklas Muennighoff", "Marzieh Fadaee", "Julia Kreutzer", "Sara Hooker"]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pages 15894–15939"
arxiv: "2402.07827"
doi: 10.18653/v1/2024.acl-long.845
summary: "Paper introducing Aya 101, a 13-billion-parameter massively multilingual instruction-tuned model, fine-tuned from the mT5-XXL checkpoint on an instruction mixture covering 101 languages."
review: draft
---

## What it shows

- Aya is a 13-billion-parameter model built by fine-tuning the mT5-XXL checkpoint on an instruction mixture covering 101 languages, over half of them lower-resourced (Section 1, Figure 1; Section 3.1).
- The fine-tuning mixture draws on six sources — xP3x, the Data Provenance Collection, the templated and translated subsets of the Aya Collection, the Aya Dataset and ShareGPT-Command — over 203M instances, with a training budget of 25M samples over 30,000 update steps (Sections 2, 3.1, Table 1).
- The instruction fine-tuning runs with the Adafactor optimizer at a learning rate of $3\times 10^{-4}$ and a batch size of 256, with input and target sequence lengths of 1024 (Section 3.1).
- Aya outperforms mT0 and BLOOMZ on the majority of tasks while covering double the number of languages (Abstract): the comparison with BLOOMZ runs on the held-out discriminative tasks (Section 5.1, Table 5), and on the generative tasks the paper compares with mT0x alone, because mT0's and BLOOMZ's finetuning mixture includes the evaluation splits (Section 5.2).
- On the simulated win rates the paper compares Aya with mT0 and mT0x and prefers it in all languages; on the human evaluation Aya is largely preferred across languages (Section 5.4).
- Multilingual safety context distillation, fine-tuning the model on refusals sampled from a teacher with safety preambles, reduces the fraction of harmful generations for adversarial prompts by 78–89% as judged by human experts, at a cost of 0.2–3.2 points on general benchmarks (Sections 1, 6.4).

## Limits

- The report states no number of parameters more precise than "13 billion" and gives no per-language or per-task architecture table of its own; the released configuration and the mT5 paper describe the architecture it fine-tunes (Section 3.1).
- The safety mitigation is evaluated on adversarial prompts translated from a fixed set, which the report itself says captures an Anglo-centric view of harmfulness (Section 9).
