---
type: paper
title: "Terminal-Bench: Benchmarking Agents on Hard, Realistic Tasks in Command Line Interfaces"
authors: [Mike A. Merrill, Alexander G. Shaw, Nicholas Carlini, Boxuan Li, Harsh Raj, Ivan Bercovich, Lin Shi, Jeong Yeon Shin, Thomas Walshe, E. Kelly Buchanan, Junhong Shen, Guanghao Ye, Haowei Lin, Jason Poulos, Maoyu Wang, Marianna Nezhurina, Jenia Jitsev, Di Lu, Orfeas Menis Mastromichalakis, Zhiwei Xu, Zizhao Chen, Yue Liu, Robert Zhang, Leon Liangyu Chen, Anurag Kashyap, Jan-Lucas Uslu, Jeffrey Li, Jianbo Wu, Minghao Yan, Song Bian, Vedang Sharma, Ke Sun, Steven Dillmann, Akshay Anand, Andrew Lanpouthakoun, Bardia Koopah, Changran Hu, Etash Guha, Gabriel H. S. Dreiman, Jiacheng Zhu, Karl Krauth, Li Zhong, Niklas Muennighoff, Robert Amanfu, Shangyin Tan, Shreyas Pimpalgaonkar, Tushar Aggarwal, Xiangning Lin, Xin Lan, Xuandong Zhao, Yiqing Liang, Yuanli Wang, Zilong Wang, Changzhi Zhou, David Heineman, Hange Liu, Harsh Trivedi, John Yang, Junhong Lin, Manish Shetty, Michael Yang, Nabil Omi, Negin Raoof, Shanda Li, Terry Yue Zhuo, Wuwei Lin, Yiwei Dai, Yuxin Wang, Wenhao Chai, Shang Zhou, Dariush Wahdany, Ziyu She, Jiaming Hu, Zhikang Dong, Yuxuan Zhu, Sasha Cui, Ahson Saiyed, Arinbjörn Kolbeinsson, Jesse Hu, Christopher Michael Rytting, Ryan Marten, Yixin Wang, Alex Dimakis, Andy Konwinski, Ludwig Schmidt]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2601.11868"
summary: "Introduces Terminal-Bench, a framework and benchmark of 89 crowd-sourced, human-verified tasks in computer terminal environments for evaluating agents, and reports that frontier models and agents resolve less than 65% of them."
review: draft
---

## What it shows

- Terminal-Bench is a framework for building realistic tasks that agents solve through a terminal: each task is an instruction, a Docker image, a set of tests, an example (oracle) solution and a time limit, and the tests check the final state of the container rather than the agent's commands or console output (Abstract, Sections 1 and 2.1).
- Terminal-Bench 2.0 is a dataset of 89 challenging tasks, selected from 229 tasks created by 93 contributors on the basis of the author's difficulty assessment and a quality assessment by three experienced human reviewers; each task went through an automated solvability check, a contributor checklist, a language-model review tool, manual reviewer checks, runs of several language models and of Terminus 2, an adversarial exploit agent, and two final auditors, with roughly three reviewer-hours per task (Sections 2.2 and 2.3).
- Tasks are specified in the Harbor task format and run with the Harbor harness, which supports popular agents such as Claude Code, Codex CLI, OpenHands and Mini-SWE-Agent, as well as Terminus 2, a neutral scaffold with a single headless-terminal tool that completes tasks using only Bash commands (Sections 2.1, 3.1 and 3.4).
- In the paper's evaluation of six agents across 16 frontier models, in 32,155 trials, frontier models and agents resolve less than 65% of the tasks and smaller models around 15%: the highest average resolution rate is 63% (Codex CLI with GPT-5.2), and the best open-weight model results reach 36% (Terminus 2 with Kimi K2 Thinking) (Sections 1, 3 and 4).
- The paper defines an empirical difficulty of a task from Terminus 2's pass rate across the frontier models (easy at 66.7% or more of the models, medium between 33.3% and 66.7%, hard below) and reports a positive correlation between it and the authors' human difficulty estimates, r = 0.436 (Section 4.3).
- The paper derives a failure taxonomy for agent trajectories, with three high-level classes — Execution, Coherence and Verification — built from the Multi-Agent System Taxonomy, and a command-level failure taxonomy, finding that the most frequent command failure is calling an executable that is not installed or not in `PATH` (24.1% of failures) (Sections 4.4, 4.5 and Appendices C and E).

## Limits

- The benchmark is outcome-driven: the tests check only the final state of the container, so an agent that reaches an acceptable state by another route passes; the paper notes that an agent could in principle locate the dataset and read the oracle solutions, though it reports no observed case of this (Section 5).
- The paper acknowledges that tasks may still fall short of its verification criteria despite the review process, and that internet access introduces external dependencies that can make task environments vary over time (Section 5).
- The dataset may be trained on: the repository carries a Big-Bench canary string for decontamination, but the paper says options for preventing intentional contamination are limited (Section 5).
- The number of tasks has grown since the paper: the project's website lists later releases (Terminal-Bench 2.1, 3, 4 and 4.1, and other task sets, at the time of writing), so 89 is the size of the 2.0 dataset that this paper reports and evaluates on, not a fixed size of the benchmark.
- The paper evaluates only Terminal-Bench 2.0 and reports no results on later releases; its evaluation is the authors' own.
