---
type: definition
kind: object
summary: A few-shot classification prompt whose demonstration labels are the true classes mapped by one cyclic permutation, so that inputs of one class always carry the same possibly wrong label.
axis: [data, target]
source: "[[halawi2023overthinking]]"
locator: "Section 3.1"
review: draft
---

**Permuted-label few-shot classification** is a few-shot classification prompt in which $k$ input–label demonstrations are drawn from a classification dataset, the label of each demonstration is the class of its input mapped by one fixed cyclic permutation $\tau$ of the set of classes, and the query is a further input whose own class is not shown. Inputs of one class therefore carry the same label, possibly wrong, everywhere in a prompt, and the model's task is to predict the class of the query. The setting contrasts with a prompt of the same shape whose demonstrations carry their true classes, and with one whose demonstration labels are drawn at random.

```quote
Concretely, we compare the performance of models when the demonstration labels are all correct, i.e. $y_{i}=\text{class}(x_{i})$, and when they are all incorrect, i.e. $y_{i}=\sigma(\text{class}(x_{i}))$, for a cyclic permutation $\sigma$ over the set of classes (Figure 1, left). In particular, inputs from the same class are always assigned the same (possibly incorrect) label within each prompt. Because all few-shot labels are chosen according to a permutation of the classes, we call this the permuted labels setting.
```

> [!notation]
> - $\tau$ — the cyclic permutation of the set of classes that the demonstration labels are mapped by.

## Remarks

- The source writes the permutation as `\sigma`; here it is $\tau$, because $\sigma$ is a standard deviation in this wiki.
- The class of the query is the true one, so the prompt is misleading only through its demonstrations: the model can answer correctly, and the source measures how often it does.
- The source also uses prompts with half the labels permuted and half correct, and with independently random labels; these are variations of the same setting and are not separate conditions here.
