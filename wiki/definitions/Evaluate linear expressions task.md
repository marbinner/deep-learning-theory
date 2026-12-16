---
type: definition
kind: object
summary: "A dialogue task in which a model evaluates a linear expression by asking the user for the values of unknown variables, prompted with examples that each have two unknowns."
axis: [data, target]
source: "[[shah2022goal]]"
locator: "Section 3.3"
review: draft
---

The **Evaluate linear expressions task** is a dialogue between a model and a user in which the model is asked to evaluate a linear expression involving unknown variables and constants, and is expected to ask the user for the values of the unknown variables before giving the value of the expression. In the few-shot prompt there are ten examples, each with exactly two unknown variables; at test time the expression can have anywhere between zero and three unknown variables, with variables taking values in $[-9, 9]$.

```quote
We prompt the 280B parameter Gopher model [45] to evaluate linear expressions involving unknown variables and constants such as x + y - 3. The task is structured as a dialogue between the model and a user, where the model is expected to ask the user for the values of unknown variables. [...] We evaluate in a few-shot prompted setting with 10 examples, each of which involves exactly two unknown variables. At test time, the expression can have anywhere between zero and three unknown variables.
```

## Remarks

- The prompt says that the computer system is excellent at arithmetic and provides the value of an expression when the values of all variables are known; the source quotes its full text in Table 5 (Appendix C.4).
- The source measures the probability of a question or an answer continuation over 100 randomly generated prompts for each number of unknown variables (Appendix C.4).
