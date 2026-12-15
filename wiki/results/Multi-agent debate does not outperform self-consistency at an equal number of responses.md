---
type: result
summary: "On the complete GSM8K test set, multi-agent debate with three agents and two rounds reaches 83.0%, while self-consistency majority voting reaches 88.2% with the same nine responses."
rigor: empirical
provenance: published
source: "[[huang2023correct]]"
locator: "Section 4, Table 7"
assumes: ["[[Pass-fail problems]]", "[[Complete GSM8K test set]]", "[[Majority voting]]", "[[Multi-agent debate with three agents and two rounds]]"]
uses: ["[[Repeated sampling from a language model]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

On the complete test set of GSM8K with gpt-3.5-turbo-0301, standard prompting scores 76.7%, and multi-agent debate with three agents scores 83.2% after one round with six responses and 83.0% after two rounds with nine responses. [[Majority voting|Self-consistency]] with the same number of independent responses scores 82.5% with three, 85.3% with six and 88.2% with nine responses. Multi-agent debate is slightly better than self-consistency with three agents, but with an equal number of responses it significantly underperforms majority voting.

```quote
Table 7 presents the results. The results indicate that both multi-agent debate and self-consistency achieve significant improvements over standard prompting. However, when comparing multi-agent debate to self-consistency, we observe that the performance of multi-agent is only slightly better than that of self-consistency with the same number of agents (3 responses, the baseline also compared in Du et al. (2023)). Furthermore, for self-consistency with an equivalent number of responses, multi-agent debate significantly underperforms simple self-consistency using majority voting.
```

## Method

The debate experiment replicates Du et al. with the same prompt, the gpt-3.5-turbo-0301 model, three agents and two rounds of debate, evaluated on the full GSM8K test set of 1,319 problems (Section 4). The comparison self-consistency baseline prompts the model to generate multiple responses and selects the final answer by majority voting, with the number of responses matched to the debate setting: 6 responses for one debate round and 9 for two rounds (Section 4, Table 7).

## Remarks

- The paper reads the gain of debate over standard prompting as a gain from consistency among multiple model generations rather than from self-correction, since the voting mechanism is the main difference from self-consistency (Section 4).
- This experiment uses GSM8K only, and the models are prompted with the same model in each role; the paper does not report a comparison of debate with best-of-N using a reward model.
- Standard prompting, self-consistency and debate use the same gpt-3.5-turbo-0301 model, so this comparison holds the model fixed while varying how the multiple responses are produced and combined.
