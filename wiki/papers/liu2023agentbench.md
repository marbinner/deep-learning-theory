---
type: paper
title: "AgentBench: Evaluating LLMs as Agents"
authors: [Xiao Liu, Hao Yu, Hanchen Zhang, Yifan Xu, Xuanyu Lei, Hanyu Lai, Yu Gu, Hangliang Ding, Kaiwen Men, Kejuan Yang, Shudan Zhang, Xiang Deng, Aohan Zeng, Zhengxiao Du, Chenhui Zhang, Sheng Shen, Tianjun Zhang, Yu Su, Huan Sun, Minlie Huang, Yuxiao Dong, Jie Tang]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2308.03688"
summary: "Introduces AgentBench, a benchmark of eight interactive environments in three groundings — code, game and web — where 29 LLMs act as agents with chain-of-thought prompting, finding a large gap between top commercial and open-source models."
review: draft
---

## What it shows

- AgentBench is a multi-dimensional benchmark of 8 distinct interactive environments — Operating System, Database, Knowledge Graph, Digital Card Game, Lateral Thinking Puzzles, House-Holding (ALFWorld), Web Shopping (WebShop) and Web Browsing (Mind2Web) — in three types of grounding: code, game and web; five of the eight are created for the first time (Abstract, Sections 1 and 3).
- It evaluates an LLM's core abilities as an agent — following instructions, coding, knowledge acquisition, logical reasoning and commonsense grounding — in environments where a text-only LLM acts as an autonomous agent over multiple rounds, with chain-of-thought prompting and no task-specific fine-tuning (Sections 1 and 3).
- Each environment has its own metric (Table 2): success rate for Operating System, Database and House-Holding, answer F1 for Knowledge Graph, a weighted win rate for Digital Card Game, game progress for Lateral Thinking Puzzles, matching reward for Web Shopping and step success rate for Web Browsing; the overall score rescales each task's average across all evaluated models to 1 and averages, using each task's reciprocal average score as a fixed weight (Sections 3, 4.1 and Table 2).
- The benchmark provides a Dev split of 269 and a Test split of 1,014 problems across the eight environments, about 3k and 11k inference calls, approximately the amount MMLU requires (Section 4.1, Table 2).
- Over 29 API-based and open-source LLMs (all open-source ones no larger than 70B), top commercial LLMs act as agents far better than open-source competitors: gpt-4 reaches an overall score of 4.01 against 0.78 for llama-2-70b-chat, and the most capable open-source model in the paper's evaluation is codellama-34b, with 0.96 (Sections 1 and 4.2, Table 3).
- The predominant failure is Task Limit Exceeded (the agent does not solve the problem within the maximum rounds), pointing to weak long-term reasoning and decision-making; invalid format errors are frequent in Database and Digital Card Game, and invalid action errors in House-Holding and Web Browsing (Section 2, Section 4.3 and Table 4).
- Code training has an ambivalent impact: the codellama series does better on tasks with a static procedure such as Web Shopping but worse on Digital Card Game and Operating System than the llama-2 series; high-quality alignment data helps, as vicuna-13b outperforms llama-2-13b on AgentBench despite the same base model (Section 4.3).
- Training on code has "ambivalent impacts on different agent tasks", and improving instruction following and training on high-quality multi-round alignment data could improve agent performance (Abstract, Section 4.3).

## Limits

- The evaluation covers only text-only LLMs prompted with chain-of-thought, without multiple trials, repeated generations or advanced strategies such as reflection or search; the paper evaluates with the most primitive CoT, which it says is the easiest, cheapest and most common way to deploy LLM agents (Section 2).
- Open-source models are limited to those no larger than 70B parameters because of computing resources (Abstract; Section 4.1), so the gap it measures is against models of at most that size.
- The environments are either created for the benchmark (five of eight) or adapted from existing datasets (ALFWorld, WebShop, Mind2Web) with simplifications to make them prompt-only for LLMs (Sections 1, 3 and Appendices G to I).
- The overall score depends on the set of evaluated models: it rescales each task's average across the 29 models tested in the paper to 1, and fixes the weights from those models' reciprocal average scores, so scores of later studies are computed with those fixed weights rather than recomputed (Section 4.1).