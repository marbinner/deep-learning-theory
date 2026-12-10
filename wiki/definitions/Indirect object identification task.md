---
type: definition
kind: object
summary: A sentence-completion task in which a sentence names two people and repeats one of them as the subject, and the model must predict the other name.
axis: [data, target]
source: "[[wang2022interpretability]]"
locator: "Section 2, Task description"
review: draft
---

The **indirect object identification task** (IOI) is a next-token prediction task on sentences with an initial dependent clause and a main clause. The initial clause names an indirect object and a subject, as in "When Mary and John went to the store", and the main clause refers to the subject a second time and gives something to the indirect object, as in "John gave a drink to". The token to be predicted is the name of the indirect object, here "Mary": of the two names in the sentence, the model must predict the one that is not the subject of the last clause.

The examples are generated from 15 templates with random single-token names, places and items. The subject occurs twice, once in each clause, and the indirect object once; the two occurrences of the subject are written $S_1$ and $S_2$ when their positions matter. Performance is measured by the **logit difference**, the logit of the indirect object minus the logit of the subject, so that a positive value means the correct name is favoured, and by the **IO probability**, the probability the model puts on the indirect object.

```quote
The initial clause introduces the indirect object (IO) “Mary” and the subject (S) “John”. The main clause refers to the subject a second time, and in all our examples of IOI, the subject gives an object to the IO. The IOI task is to predict the final token in the sentence to be the IO. We use ‘S1’ and ‘S2’ to refer to the first and second occurrences of the subject, when we want to specify position. We create dataset samples for IOI using 15 templates (see Appendix E) with random single-token names, places and items.
```

> [!notation]
> - $S_1$, $S_2$ — the first and second occurrences of the subject in a sentence.
> - $p_{\mathrm{ABC}}$ — the distribution of sentences from the same templates with three unrelated random names.

## Remarks

The name is the paper's. It is a task on natural text, not a synthetic formal language: the sentences are English sentences from templates, and the model that the paper studies is GPT-2 small, a pretrained language model. The paper also uses a second distribution, written $p_{\mathrm{ABC}}$, with three unrelated random names in place of the subject and the indirect object, as the reference distribution for its ablations; it is not the task but the counterfactual that the interventions use.
