---
type: definition
kind: object
axis: data
summary: A corpus of text reduced to the counts of how often each word occurs in the context of each other word.
source: "[[Levy and Goldberg (2014)]]"
locator: "Section 2, setting and notation"
review: draft
---

**Word-context co-occurrence data** is a corpus of text together with the counts of the word-context pairs it contains. A corpus is a sequence of tokens drawn from a finite vocabulary, and the contexts of a word are the words within a window of $q$ tokens to either side of it, so that the corpus is summarized by how often each word and each context occur together, and how often each occurs at all.

$$n_{az} = \#\{(t, t') : \text{the word at } t \text{ is } a \text{ and the context at } t' \text{ is } z, \ 0 < |t - t'| \le q\} .$$

The entry $n_{az}$ is the number of times the word $a$ and the context $z$ occur together, $n_a = \sum_z n_{az}$ and $n_z = \sum_a n_{az}$ are its sums over the other index, and $n = \sum_{a,z} n_{az}$ is the number of pairs, which is the number of training examples. The vocabulary need not be the same for words and for contexts, and the counts need not come from a natural-language corpus: any collection of discrete items and their co-occurrences has this form.

```quote
The skip-gram model assumes a corpus of words $w \in V_W$ and their contexts $c \in V_C$, where $V_W$ and $V_C$ are the word and context vocabularies. [...] We denote the collection of observed words and context pairs as $D$. We use $\#(w,c)$ to denote the number of times the pair $(w,c)$ appears in $D$. Similarly, $\#(w) = \sum_{c' \in V_C} \#(w,c')$ and $\#(c) = \sum_{w' \in V_W} \#(w',c)$ are the number of times $w$ and $c$ occurred in $D$, respectively.
```

> [!notation]
> - $\mathcal{W}$ — the vocabulary: the finite set of words that the corpus is made of.
> - $a$ — a word of the vocabulary.
> - $z$ — a context word.
> - $q$ — the size of the context window: two words count as a pair when they are at most $q$ positions apart, the focus word itself excluded.

## Remarks

- The source writes `#(w,c)` for $n_{az}$ and `|D|` for $n$, and calls the collection of observed pairs `D`. This page uses the counts as the object, so that a statement can be about them.
- The window is part of the data, not of the model: two corpora with different windows give two different sets of counts, and the source notes that other definitions of contexts are possible (Section 2).
- The source draws its negative contexts from the unigram distribution of the counts, so that $n_z / n$ is the probability of drawing $z$ as a negative example (Section 2). The word2vec implementation draws them from a smoothed distribution instead, which the source mentions in a footnote and does not use.
