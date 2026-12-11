---
type: paper
title: "SWE-bench: Can Language Models Resolve Real-World GitHub Issues?"
authors: [Carlos E. Jimenez, John Yang, Alexander Wettig, Shunyu Yao, Kexin Pei, Ofir Press, Karthik Narasimhan]
year: 2024
venue: "The Twelfth International Conference on Learning Representations"
arxiv: "2310.06770"
summary: "Introduces SWE-bench, a benchmark of 2,294 task instances drawn from real GitHub issues and pull requests across 12 Python repositories, which a model must resolve by editing the codebase; the evaluated models resolve only a few percent."
review: draft
---

## What it shows

- [[SWE-bench]] is an evaluation benchmark of 2,294 task instances built from merged pull requests of 12 popular open-source Python repositories that resolve a GitHub issue and change test files, after a three-stage pipeline of scraping, attribute-based filtering and execution-based filtering that requires at least one fail-to-pass test (Abstract, Sections 2.1 and 2.3, Appendix A.1).
- A model is given an issue description and a codebase and must generate a patch that resolves the issue; the patch is applied to the codebase and the repository's unit and system tests are run, and the metric is the percentage of task instances for which the patch applies and every fail-to-pass and pass-to-pass test passes (Sections 2.2 and A.4).
- SWE-bench task instances are large: the average issue text is 195 words, the average codebase has 3,010 non-test files and 438K lines, and the reference patches edit on average 1.7 files, 3 functions and 32.8 lines (Table 1, Section 2.3).
- The paper also releases SWE-bench Lite, a subset of 300 instances sampled to be more self-contained, with a focus on functional bug fixes, covering 11 of the 12 repositories (Section 2.4), and SWE-bench-train, 19,000 non-testing issue-pull-request pairs from 37 further repositories, on which it fine-tunes CodeLlama-Python into SWE-Llama 7b and 13b with LoRA (Sections 1 and 3, Appendix B.1).
- With BM25 retrieval, Claude 2 resolves 1.96% of the issues and Claude 3 Opus 3.79%; with the oracle retrieval that gives the files edited by the reference patch, Claude 2 reaches 4.8% (Abstract, Sections 4.1 and 5, Tables 5 and 18). The paper calls Claude 2 its best-performing model, but its Table 5 gives Claude 3 Opus the higher rate.
- Difficulty correlates with context length: as the total input length grows, Claude 2's resolution rate drops, and, in the oracle retrieval setting, performance is similar on instances from before and after 2023 for most models, with the exception of GPT-4. The authors read the similarity for most models as largely promising, suggesting that the models are unlikely to address issues simply by generating a more recent version of a repository (Section 5, Table 7).
- Model-generated patches that apply are shorter than the reference patches, add and remove fewer lines, and rarely edit more than one file (Section 5, Table 8).

## Limits

- All task instances are in Python and drawn from 12 repositories; the authors say they hope to extend the collection procedure to more programming languages and domains (Section 7).
- The experiments establish a baseline with the simplest approaches: retrieval of files plus a single generation, and the authors do not intend to constrain future methods such as agent-based or tool-augmented approaches (Section 7).
- The paper notes that relying solely on execution-based testing is insufficient to guarantee reliable performance, since generated code can be less comprehensive, efficient or readable than human solutions (Section 7).
- The paper's evaluation gives each model a context limit and a retrieval step, because the codebases are too long to fit a model's context window (Section 4.1).
