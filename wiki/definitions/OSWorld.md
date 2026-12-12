---
type: definition
kind: object
family: benchmark
summary: "OSWorld: a real computer environment for multimodal agents and a benchmark of 369 computer tasks scored by execution-based evaluation scripts, on which the best evaluated agent reaches 12.24% against 72.36% for humans."
source: "[[xie2024osworld]]"
locator: "Abstract and Sections 2, 3 and 3.4"
measures: "Whether an agent can complete open-ended computer tasks in real operating systems, through raw keyboard and mouse control of real web and desktop applications: each task's evaluation script awards 1 when the goal is achieved, a positive decimal under 1 when it is partially achieved or an infeasible task is correctly reported infeasible, and 0 otherwise."
domain: [agentic, other]
metric: "The execution-based success rate the paper reports: each task carries a custom evaluation script that inspects the environment's final state and retrieves files and data from the cloud and from real-time sources, and awards 1 when the goal is achieved, a positive decimal under 1 when it is partially achieved or an infeasible task is correctly reported infeasible, and 0 otherwise; the paper does not state how the per-task rewards are aggregated into the success rates it reports."
items: 369
review: draft
---

**OSWorld** is a real computer environment for multimodal agents and the benchmark of 369 computer tasks built on it: each task is an instruction over real web and desktop applications — Chrome, VLC, Thunderbird, VS Code, LibreOffice, GIMP, and the basic OS apps — in open domains, OS file I/O, and workflows spanning multiple applications, running in a virtual machine over Ubuntu, with 43 further tasks for Windows ([[xie2024osworld]], Abstract, Sections 3 and 3.1). The paper formalises a task as a partially observable Markov decision process in which the observation is the natural-language instruction together with a desktop screenshot, an accessibility (a11y) tree, or a combination, the environment also provides terminal output, and the agent outputs executable keyboard and mouse actions as Python code for the library `pyautogui`, together with the special actions WAIT, FAIL and DONE (Sections 2.1, 2.3, 2.4, App. A.2). Every task comes with a configuration that sets up an initial state, chosen to imitate real work in progress rather than a fresh desktop, and with its own evaluation script: the benchmark holds 302 distinct initial states and 134 unique execution-based evaluation functions, and the reward of a task is 1 when the final state meets the task's objective, a positive decimal under 1 when it is partially achieved or an infeasible task is correctly reported infeasible, and 0 otherwise (Sections 2.1, 2.2.2, 2.2.3, 3.2 and Table 3). The paper reports that human annotators complete 72.36% of the tasks while the best evaluated agent, GPT-4 with the accessibility tree, reaches 12.24%, and that agents mainly struggle with GUI grounding and operational knowledge (Abstract, Section 4.2, Table 5).

```quote
we introduce OSWorld, the first-of-its-kind scalable, real computer environment for multimodal agents, supporting task setup, execution-based evaluation, and interactive learning across various operating systems such as Ubuntu, Windows, and macOS. [...] Building upon OSWorld, we create a benchmark of 369 computer tasks involving real web and desktop apps in open domains, OS file I/O, and workflows spanning multiple applications. Each task example is derived from real-world computer use cases and includes a detailed initial state setup configuration and a custom execution-based evaluation script for reliable, reproducible evaluation.
```

## Remarks

- The 369 tasks of the Ubuntu set break down as 268 single-application tasks (72.6%), 101 multi-application workflow tasks (27.4%), 30 infeasible tasks (8.1%) and 84 tasks integrated from other benchmarks such as NL2Bash, Mind2Web, SheetCopilot, PPTC and GAIA (22.8%) ([[xie2024osworld]], Section 3, Table 3).
- The 43 Windows tasks are adaptations of the Ubuntu set and require activation by the user because of copyright restrictions, and the paper uses them for analysis (Section 3, footnote 4).
- The interaction loop of the paper's baselines runs at most 15 steps per task, a limit the authors set heuristically (Section 4.1).
- The paper compares OSWorld with prior digital-agent benchmarks in its Table 4, by executable environment, environment scalability, multimodal support, cross-app tasks, intermediate initial state, and number of execution-based evaluation functions; [[GAIA]] is among the benchmarks whose examples OSWorld integrates.
- The benchmark family has no property for the operating system or the applications a benchmark covers, so this note does not record them as properties; they are stated in the body above, from Section 3.1 of the source.
