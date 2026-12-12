---
type: paper
title: "BigCodeBench: Benchmarking Code Generation with Diverse Function Calls and Complex Instructions"
authors: [Terry Yue Zhuo, Minh Chien Vu, Jenny Chim, Han Hu, Wenhao Yu, Ratnadira Widyasari, Imam Nur Bani Yusuf, Haolan Zhan, Junda He, Indraneil Paul, Simon Brunner, Chen Gong, Thong Hoang, Armel Randy Zebaze, Xiaoheng Hong, Wen-Ding Li, Jean Kaddour, Ming Xu, Zhihan Zhang, Prateek Yadav, Naman Jain, Alex Gu, Zhoujun Cheng, Jiawei Liu, Qian Liu, Zijian Wang, Binyuan Hui, Niklas Muennighoff, David Lo, Daniel Fried, Xiaoning Du, Harm de Vries, Leandro von Werra]
year: 2025
venue: "The Thirteenth International Conference on Learning Representations (ICLR 2025), Oral"
arxiv: "2406.15877"
summary: "Introduces BigCodeBench, 1,140 Python tasks that invoke function calls from 139 libraries across 7 domains; in its evaluation of 60 LLMs the best solves 60% of them, against 97% for humans."
review: draft
---

## What it shows

- [[BigCodeBench]] is a benchmark of 1,140 fine-grained, function-level Python programming tasks that challenge LLMs to invoke multiple function calls as tools from 139 libraries across 7 domains (Abstract, Section 1).
- The tasks are built by a human-LLM collaboration framework of three stages — data synthesis from ODEX seed examples with GPT-4, semi-automatic program refactoring and test-case generation in a Code Interpreter session with 13 human annotators, and human curation — moving from 4,718 synthesized samples to 1,223 refactored tasks and, after curation, to the 1,140 tasks of the benchmark, with instructions inside PEP-257-structured docstrings and at least five test cases each, encapsulated in the unittest framework with a complex test setup (Sections 2, 2.1–2.3).
- Each task has 5.6 test cases on average, with an average branch coverage of 99% and an average ground-truth solution of 33.5 lines and a cyclomatic complexity of 10.0, more rigorous execution-based evaluation and longer prompts than HumanEval, DS-1000 and ODEX (Abstract, Table 1).
- The ground-truth solutions cover 723 function calls from 139 libraries — 281 calls from 77 standard libraries and 442 from 62 external libraries — across 7 domains, far more diverse than the tools of HumanEval, DS-1000 and ODEX (Section 3, Table 1).
- BigCodeBench-Instruct is a variant whose prompts are the docstrings transformed by pre-defined rules into short natural-language instructions that keep only essential information, assessing a model's understanding of human requirements without the verbose context (Section 2.4).
- In an evaluation of 60 LLMs on BigCodeBench-Complete and 35 instruction-tuned LLMs on BigCodeBench-Instruct, with the unbiased pass@$k$ of [[chen2021evaluating]], the best model GPT-4o solves 60% of the tasks on BigCodeBench-Complete and less than 50% on BigCodeBench-Instruct, against a human performance of 97% measured on 33 sampled tasks (Abstract, Sections 1, 2.3, 4).
- Instruction-tuned LLMs can omit essential import statements and constants from the long prompts ("model laziness"); GPT-4 tends to omit much more context and perform poorly on BigCodeBench-Complete. The mean calibrated pass@1 of instruction-tuned LLMs on BigCodeBench-Complete is 40.7% against 35.7% for their paired base LLMs (Section 4.1). Models perform worse on average on BigCodeBench-Instruct, by 8.5% in pass@1, while keeping a similar ranking (Section 4.1).
- Among the 60 evaluated models, tool-use analysis on the calibrated greedy decoding results finds that models use the imported libraries in more than 70% of tasks; in the passed solutions, 59.5% contain function calls not contained in the ground truths (Section 4.2, Table 2).

## Limits

- All tasks are in Python and function-level; the paper motivates this against repository-level tasks, which need cross-file information, and against benchmarks that run an agent framework (Sections 2.1 and 5).
- The tasks are synthesized by GPT-4 from ODEX seed examples under human supervision, not taken from real repositories; the paper argues this covers a broader range of software tasks than SWE-bench's GitHub-derived instances, which it says limits their diversity (Sections 2.1 and 5).
- The task prompts are not human-written from scratch: the docstrings are LLM-refined and human-corrected, and the paper reports that 97% (32 of 33) of sampled tasks passed all test cases when 11 annotators wrote solutions for them (Section 2.3).
- The number of Instruct tasks is not stated in the text: Table 1 lists 663.2 as the mean prompt length in characters of BigCodeBench-Instruct, and the paper reports no count of its tasks (Table 1).
- The 97% human performance is measured on a random sample of 33 finalized tasks with the lead annotator as the single evaluator, not on the full benchmark (Section 2.3).
