---
type: result
summary: "On pools of math responses, some reward models select a correct answer less often at larger sample counts even as the chance of including a correct answer grows."
rigor: empirical
provenance: published
source: "[[yano2026tail]]"
locator: "Section 6, Figure 3"
assumes: ["[[Subsampling scored pools of math responses]]", "[[Pass-fail problems]]", "[[Best-of-N sampling]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Test-time compute scaling]]", "[[Selection with a fallible verifier]]"]
review: draft
---

In the comparisons on MATH with Pythia-12B and Llama-3-8B-Instruct and on GSM8K with Llama-3-8B-Instruct, some [[Best-of-N sampling|best-of-$N$]] accuracy curves rise and then fall as the number of candidates grows. The [[Coverage of repeated sampling|oracle coverage]] curves continue to improve. The decline occurs for some combinations of generator, task and reward model.

```quote
The gap between BoN and oracle selection often widens with $n$, and some settings exhibit non-monotonic BoN accuracy.
```

## Method

The authors score existing pools of 10,000 responses per problem and generator from [[brown2024large]]. At each budget they repeatedly sample from the pool and compare selection by the highest reward with success whenever any answer is correct. They average over 1,000 repetitions (Section 6, Setting).

## Remarks

Figure 3 reports averages across problems at the budgets evaluated. It does not locate the first harmful draw for an individual problem.
