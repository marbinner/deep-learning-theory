---
type: definition
kind: object
summary: "A formal grammar whose rules rewrite a single non-terminal symbol to any string of terminals and non-terminals; the language it generates is context-free."
source: "[[deletang2023neural]]"
locator: "Section 3, Generative grammar"
uses: ["[[Formal language]]"]
review: draft
---

A **context-free grammar** is a formal grammar — a finite set of terminals, a finite set of non-terminals, a start symbol and a finite set of production rules — in which every rule rewrites one non-terminal symbol to any string of terminals and non-terminals, whatever stands around it. The language it generates is the set of all words of terminals it can build from its start symbol; these are the [[Chomsky hierarchy|context-free languages]].

```quote
A formal grammar (Chomsky, 1956) is defined by a finite set of terminal symbols, a finite set of non-terminal symbols, a distinctive start symbol, and a finite set of production rules that map from non-terminal symbols to other symbols. [...] For example, $B$ is not regular, since the right-hand side contains a variable enclosed by two terminal symbols, but context-free, since the left-hand side consists of a single nonterminal symbol.
```

> [!notation]
> - $A$ — a non-terminal symbol of a grammar, as the source's production rules write it.
> - $P$ — the start symbol of the example grammar above.
> - $\varepsilon$ — the empty word; the source writes it `\epsilon`.

## Remarks

- The quote collects the source's definition of a formal grammar and its sentence on why the palindrome language is context-free but not regular. The rule itself is Table 1's row for the context-free level, which the source writes as `A \rightarrow \alpha` with `\alpha` a string of terminals and/or non-terminals, empty allowed; the statement above says that the left-hand side is a single non-terminal, which the source's example sentence says — the left-hand side consists of a single nonterminal symbol. The source writes the rewriting arrow as `\rightarrow`, which this wiki writes `\to`; the quote keeps the source's spelling.
- The binary palindrome grammar of the source, $P\to\varepsilon\mid 0\mid 1\mid 0P0\mid 1P1$, generates the palindromes over $\{0,1\}$, and Table 1 pairs the context-free grammar with a pushdown automaton whose memory is an infinite stack: a [[Pushdown automaton]] can match an opening symbol with a closing one across an arbitrary middle.
- The source writes the palindrome language as `B` and the alphabet as `\Sigma`; this wiki reserves those symbols as [[Formal language]] declares, and the rules above are the source's own, quoted as it states them.
- The source's example of a context-free but not regular language is the palindrome language $B$ (Section 3). The counting tasks of its benchmark are the ones of its task family, and none of them is the two-block count $\{0^{k}1^{k}~|~k>0\}$; the separation of the counting languages from the regular ones is the [[Pumping lemma for regular languages]].
