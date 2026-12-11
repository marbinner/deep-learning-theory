---
type: definition
kind: object
summary: "The task of deciding membership of a word in a formal language, or of predicting the set of symbols that may come next."
axis: [data, target]
source: "[[sarrof2024expressive]]"
locator: "Section 2.3, Formal Language Prediction and Recognition"
review: draft
---

A **formal-language recognition task** is fixed by a finite alphabet and a language, a set of finite words over that alphabet. The input is a word, and the target is whether the word belongs to the language: a model with a scalar readout recognizes the language when its output on a word is one if the word belongs and zero otherwise. In the predictive form of the same task, the model reads a valid prefix and outputs the set of symbols that can come next, that is, the set of symbols for which some word of the language begins with the prefix followed by that symbol. Both forms test the model at every input length. The definition is a condition on both the data and the target because the language fixes the inputs and the correct answer at once.

```quote
Formally, for an SSM with $d_{pred}=1$, we say that it recognizes a language $L$ if the output $\rho(z_{|{\bf w}|}^{(L)})$ equals—when the SSM is run on ${\bf w}\in\Sigma^{*}$—1 if ${\bf w}\in L$ and 0 else.
[...]
we also cast formal languages into a language modeling and sequence prediction framework. We adopt the task of Bhattamishra et al. (2020), where the model is asked to output at each step in a sequence the set of possible next symbols.
```

> [!notation]
> - $\rho$ — the readout that maps the final layer's output to a prediction.

## Remarks

- The source assumes that the alphabet contains a beginning-of-sequence and an end-of-sequence symbol, each of which occurs only at the corresponding end of a word (Section 2.3).
- A negative result for recognition is stronger than one for predictive modeling: a model that cannot recognize a language cannot predict where the end of a word may appear either (Section 2.3).
- The specific language is not part of this definition; a statement that assumes it names the language in its text.
