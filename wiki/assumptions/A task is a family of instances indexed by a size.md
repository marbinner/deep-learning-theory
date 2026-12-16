---
type: assumption
summary: A task is a family of problem instances, one for every input size, given by one finite description that applies at every size, and the size of the instance is the parameter the description is written in.
axis: data
source: "[[altabaa2026]]"
locator: "Section 3.1"
review: draft
---

The instances of the task are not one dataset: the task is a family of problems, one for each input size, and one finite description defines the whole family. The size of an instance is that parameter, and the model is asked to do the task at every size with a model whose size does not grow with it.

```quote
Across all tasks, the size or complexity of the input instance is parameterized by $n$. Formally, a task is a family of problems $f=(f_{n})_{n\geq 1}$, one for each input size $n$, with a single finite description that applies to every size $n$. For example, “$\textup{{All}}(x_{1},\ldots,x_{n})=\bm{1}\{x_{i}=1,\,\forall i\in[n]\}$” is one description that defines the task for every $n$. [...] The theories we consider make claims about whether a single transformer, whose size is fixed in $n$, [...] can solve a task for all $n$.
```

## Remarks

- The condition fixes the data and the target together in the way [[Algorithmic reasoning tasks]] does, and it says what the size of an instance is: the parameter of the family, not the number of tokens of one instance. A result under it is about how the task behaves as that parameter grows.
- The source states it for its own suite of seven families of tasks (Boolean functions, indexed retrieval, sparse functions, arithmetic, Dyck languages, iterated retrieval and graph tasks) and for no other suite; it names no distribution over the instances of one size beyond the definitions in its Appendix A.