---
type: assumption
axis: data
summary: "Twenty-six out-of-distribution agentic evaluations covering over 180 environments designed to measure covert actions and generalized deceptive behavior."
source: "[[schoen2025stress]]"
locator: "Section 1 and Section 3.4"
review: draft
---

The test evaluations are 26 out-of-distribution agentic evaluations with more than 180 environments, intentionally different from the narrow synthetic training environments and covering reward-hacking, sabotage, sandbagging and strategic deception in settings from software engineering to corporate environments and game-theoretic problems.

```quote
We build 26 evaluations (180+ environments) to measure the pursuit of covert actions. These are intentionally different and out-of-distribution from our training environments. We further develop simple automatic LLM-based classifiers to measure situational awareness using the chain-of-thought.
```

## Remarks

- The paper notes that the test environments allow detection of covert actions from observable actions alone, and that it applies a stricter manual criterion for the main result using both actions and chain-of-thought (Section 3.4).
- The environments are described further in Appendix B (Section 3.4).
