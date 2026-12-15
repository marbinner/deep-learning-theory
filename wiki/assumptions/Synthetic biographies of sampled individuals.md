---
type: assumption
axis: data
summary: The training corpus is synthetic biographies of a population of individuals, each described by a small fixed number of attributes drawn from a template pool.
source: "[[zucchet2025facts]]"
locator: "Section 1.2"
review: draft
---

The corpus is a population of $N$ randomly sampled individuals, each with a unique name and a fixed small number of attributes; a document is built by sampling an individual, filling one template per attribute from a finite pool with that individual's information, and concatenating the sentences in random order. Biographies are resampled, so no two documents are identical, and the template pool is split so that evaluation runs on formulations the model did not train on. The condition fixes the kind of corpus and not the frequency law of the individuals: a statement that holds under it may say which law the individuals follow in its own text.

```quote
The dataset contains a population of $N$ randomly sampled individuals, each with a unique name and six attributes: birthdate, birthplace, university, major, company, and location. To generate a biography, we first sample an individual from the population. For each attribute, we then sample a template from a finite pool, fill it with the individual's information, and concatenate the resulting sentences in random order to form a complete biography.
```

> [!notation]
> - $N$ — the number of individuals in the population of the synthetic biography corpus.

## Remarks

- The source writes six attributes (birthdate, birthplace, university, major, company, location); the condition names the number as "a small fixed number" so that a variant corpus with another count meets it, and a statement that uses six should say so.
- The sentences of one biography are in random order and biographies are resampled; the condition does not require either, and a variant with a fixed order or repeated documents would need its own statement.
- The individuals need not be uniform: the frequency law is part of the statement that uses the condition, not of the condition itself.