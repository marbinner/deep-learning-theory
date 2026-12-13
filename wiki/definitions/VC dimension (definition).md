---
type: definition
kind: quantity
summary: The largest number of inputs that a class of binary functions can label in every possible way.
source: "[[vonluxburg2008statistical]]"
locator: "Section 5.6"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A set of $n$ inputs is **shattered** by a class $\mathcal{F}$ of binary functions when every one of the $2^n$ labelings of the set is realized by some function in the class. The **VC dimension** of $\mathcal{F}$, written $\operatorname{VCdim}(\mathcal{F})$, is the largest $n$ for which some set of $n$ inputs is shattered, and is infinite when there is no largest such $n$.

```quote
We say that a sample $Z_{n}$ of size $n$ is shattered by function class
$\mathcal{F}$ if the function class can realize any labeling on the given
sample, that is $|\mathcal{F}_{Z_{n}}|=2^{n}$. The VC dimension of
$\mathcal{F}$, denoted by $\text{VC}(\mathcal{F})$, is now defined as the largest
number $n$ such that there exists a sample of size $n$ which is
shattered by $\mathcal{F}$.
```

> [!notation]
> - $v$ — the VC dimension of the hypothesis class.

## Remarks

- The source writes the VC dimension as `\text{VC}(\mathcal{F})`; this wiki writes it $\operatorname{VCdim}(\mathcal{F})$, and $v$ for its value, which is the symbol of [[Hypothesis class of VC dimension v]] as well.
- The definition is for binary labels. The source takes the label space to be $\{-1, +1\}$; a class of functions into any two labels has the same VC dimension.
- The dimension is a property of the function class alone. It does not depend on a distribution over the inputs or the labels, which is why the bounds built on it are distribution-free and why they can be loose for a given distribution.
- A class whose VC dimension is $v$ can shatter some set of $v$ inputs and no set of $v+1$ inputs. It may fail to shatter a particular set of $v$ inputs: the definition takes the maximum over the choice of the inputs, not the minimum.
