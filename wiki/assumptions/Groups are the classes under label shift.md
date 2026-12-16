---
type: assumption
summary: The groups of the training data are the classes of a multi-class problem, so a label shift changes the class frequencies between training and test.
axis: [data]
source: "[[lu2022importance]]"
locator: "Section 3"
review: draft
---

In the [[Importance tempering]] setting of [[lu2022importance]], Section 3, the groups are the classes: the training data are multi-class data with $N_i$ samples in class $i$ drawn from distribution $p_i$, and the subgroups coincide precisely with the classes. The condition rules out the group structure of [[Groups given by label and spurious attribute]], where the groups are pairs of a label with a spurious attribute and may not align with the labels; the source says label shift is the special case of that problem in which the groups are the classes (Remark 1), and its Remark 3 says the two positions of the temperature differ only in the label-shift case, where the groups align with the labels.

```quote
In this section, we focus on the problem of label shift. In this case, the subgroups coincide precisely with the different classes (labels) of the data. [...] label shift is a special case of the problem we consider. In particular, the group variables $g_{i}$ can be different from the classes, which leads to a different selection of the temperature. [...] For a general worst group problem (i.e., where the groups are not necessarily aligned with the labels), one can only add the temperature to the last layer features ${\boldsymbol{h}}$.
```

> [!notation]
> - $C$ — the number of classes; the source writes it `$K$`.
> - $N_i$ — the number of training samples of class $i$, drawn from the class distribution $p_i$; the source writes it `$n_{i}$`, and the wiki's $n$ is the total number of training examples.

## Remarks

- The source's Section 3.2 studies this condition further under step imbalance: two class sizes, the majority ones of size `n_A` and the minority ones of size `n_B`, with the imbalance ratio of the majority size over the minority one, and a balanced test distribution. The ratio going to infinity is a regime, not part of this data condition.
- [[Importance tempering with square-root-of-group-size temperatures minimizes the worst-group bound]] and [[Importance tempering extricates minority collapse when the temperature goes on the classifier]] are stated in this setting; the source's Theorems 4 and 5, on the spurious-correlation model, are stated in the setting of [[Groups given by label and spurious attribute]].