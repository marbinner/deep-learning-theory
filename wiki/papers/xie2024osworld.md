---
type: paper
title: "OSWorld: Benchmarking Multimodal Agents for Open-Ended Tasks in Real Computer Environments"
authors: ["Tianbao Xie", "Danyang Zhang", "Jixuan Chen", "Xiaochuan Li", "Siheng Zhao", "Ruisheng Cao", "Toh Jing Hua", "Zhoujun Cheng", "Dongchan Shin", "Fangyu Lei", "Yitao Liu", "Yiheng Xu", "Shuyan Zhou", "Silvio Savarese", "Caiming Xiong", "Victor Zhong", "Tao Yu"]
year: 2024
venue: "NeurIPS 2024 Datasets and Benchmarks Track (Advances in Neural Information Processing Systems 37)"
arxiv: "2404.07972"
doi: 10.52202/079017-1650
summary: "Introduces OSWorld, a real computer environment for multimodal agents and a benchmark of 369 tasks in Ubuntu applications with execution-based evaluation, on which the best evaluated agent reaches 12.24% against 72.36% for humans."
review: draft
---

## What it shows

- OSWorld is a scalable, real computer environment (Ubuntu, Windows, macOS) in which multimodal agents control real applications with raw keyboard and mouse actions; each task has an initial-state setup configuration and a custom execution-based evaluation script (Abstract, Sections 2.2, 2.4).
- The benchmark holds 369 tasks on Ubuntu (268 single-app, 101 multi-app workflow, 30 infeasible, 84 integrated from other benchmarks) plus 43 Windows tasks, with 302 distinct initial states and 134 unique evaluation functions (Section 3, Table 3).
- Of the evaluated LLM/VLM-based agents, the best overall success rate is 12.24% (GPT-4 with the accessibility tree) against 72.36% for human annotators, and agent performance on workflow tasks involving multiple applications is far below that on single applications, while human performance stays flat across task categories (Section 4.2, Table 5).
- Analysis reports that agents struggle with GUI grounding, repeated actions, window perturbation and GUI operational knowledge, and that higher screenshot resolution and longer text-based history help (Section 5); it reports in its results that screenshot-only agents score lower but should be the ultimate configuration in the long run (Section 4.2).

## Limits

- The paper's baselines are the agents it evaluates: GPT-3.5, GPT-4, GPT-4V and GPT-4o, the Gemini series, Claude-3 Opus, Qwen-Max, Mixtral, Llama-3 and CogAgent (Section 4, Table 5, App. C.1); its scores are measured on those agents and settings.
- The evaluation is bounded by a max step limit of 15 per task, which the authors set heuristically (Section 4.1).
- The 43 Windows tasks require user activation because of copyright restrictions and are for analysis (Section 3, footnote 4).
