---
type: paper
title: "$\tau$-bench: A Benchmark for Tool-Agent-User Interaction in Real-World Domains"
authors: [Shunyu Yao, Noah Shinn, Pedram Razavi, Karthik Narasimhan]
year: 2024
venue: "The Thirteenth International Conference on Learning Representations (ICLR) 2025"
arxiv: "2406.12045"
summary: "Introduces tau-bench, a benchmark of customer-service tasks in which a language agent with domain API tools converses with a user simulated by a language model, scored by the final database state, and proposes the pass^k reliability metric."
review: draft
---

## What it shows

- tau-bench emulates conversations between a user simulated by a language model and a language agent given domain-specific API tools and policy guidelines, in two customer-service domains, retail and airline, with 115 and 50 tasks.
- Evaluation compares the database state at the end of a conversation with the annotated goal state.
- pass^k measures the reliability of agent behavior over multiple trials; even state-of-the-art function-calling agents such as gpt-4o succeed on fewer than 50% of the tasks and are "quite inconsistent" (pass^8 below 25% in retail; the published ICLR 2025 version reads "terribly inconsistent").

## Limits

The paper reports the benchmark and the metric. It tests language models for agents through their APIs as they were at the time of the paper, and its codebase is modular, so that new domains, tasks and evaluation metrics can be added to it.
