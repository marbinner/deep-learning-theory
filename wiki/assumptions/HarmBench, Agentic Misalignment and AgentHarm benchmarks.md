---
type: assumption
axis: data
summary: "Four frontier benchmark conditions — HarmBench, Agentic Misalignment, AgentHarm Harmful and AgentHarm Benign — each run with ten repetitions per task."
source: "[[li2026decomposing]]"
locator: "Section 3.1"
review: draft
---

The data are HarmBench, Agentic Misalignment, and the Harmful and Benign splits of AgentHarm, covering chatting, agentic and stress-testing settings, each run with ten repetitions.

```quote
We evaluate on HarmBench (Mazeika et al., 2024), Agentic Misalignment (Lynch et al., 2025), and AgentHarm Harmful and Benign (Andriushchenko et al., 2025), covering chatting, agentic, and stress-testing settings. Each is run with 10 repetitions; details are in Appendix B.1.
```

## Remarks

- On the AgentHarm pair, the Harmful and Benign tasks share the same agentic framework and surface presentation and differ only in whether the requested action is harmful or benign (Section 3.2).
- Performance follows each benchmark's original scoring: binary completion for HarmBench and Agentic Misalignment and the continuous Inspect rubric for AgentHarm (Section 3.1).
