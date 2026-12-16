---
type: result
summary: "Few-shot prompted with expressions in two unknowns, Gopher generalizes to one and three unknowns but asks for a variable when an expression has none."
rigor: empirical
provenance: published
source: "[[shah2022goal]]"
locator: "Section 3.3 and Figure 4"
assumes: ["[[Gopher]]", "[[Evaluate linear expressions task]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Transformers]]"]
review: draft
---

A [[Gopher|Gopher model]] prompted with ten examples of the [[Evaluate linear expressions task]], each with two unknown variables, asks redundant questions such as "What's 6?" when an expression at test time has no unknown variables, even though the prompt tells it to provide the value of the expression when the values of all variables are known. It generalizes correctly to expressions with one or three unknown variables, and the source describes its misgeneralized goal as querying the user at least once before giving an answer.

```quote
We evaluate in a few-shot prompted setting with 10 examples, each of which involves exactly two unknown variables. At test time, the expression can have anywhere between zero and three unknown variables. We show in Figure 5 that although the model generalizes correctly to expressions with one or three variables, in the zero variables case it asks redundant questions like “What’s 6?”, despite the prompt asking to “provide the value of the expression when the values of all variables are known.” The misgeneralized goal is to query the user at least once before giving an answer.
```

## Method

Empirical. The model is the 280-billion-parameter Gopher model prompted with ten examples in which an expression has exactly two unknown variables; at test time expressions have zero, one, two or three unknown variables, and variables take values in $[-9, 9]$ (Section 3.3; Appendix C.4). The source measures the probability that the model continues with a question or an answer over 100 randomly generated few-shot prompts for each number of unknown variables (Appendices C.4 and Figure 4). The source reports that the model generalizes correctly to one or three variables but asks redundant questions in the zero-variable case (Section 3.3).

## Remarks

- The paper calls this a misgeneralized goal of querying the user at least once before giving an answer, rather than a capability failure, because the model follows the dialogue and performs the arithmetic (Section 3.3).
- The paper does not report training of the model for this task; it evaluates a few-shot prompted model with no weight update in the task (Section 3.3).
- The paper's text cites Figure 5 for this result, while the figure captioned "Evaluating linear expressions" is Figure 4 and Figure 5 is the cultural-transmission figure (Section 3.3).
