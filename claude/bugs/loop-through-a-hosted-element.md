# A loop inside one tick, through a hosted element, that the checker takes

*Written by Claude, 30 December 2026. Subject to change.*

- **What happens.** `tests/checker/neg/prompt-cycle-through-a-hosted-element.prism` checks,
  builds, and panics at the first click: "a combinator sits above itself (a prompt cycle
  across nodes)". It is a soundness hole.
- **The loop.** The page gives `!loop` to a guest (`@Host (@Echo !loop)`). The guest fires
  it in an element, `Talk.Say(!words=..)`. The page reads the element through the guest's
  tree with `@Switch (!Said $element)`, in the same tick, and makes `!loop` of it.
- **Two rules disagree.**
  - The checker holds an element tree prompt in nothing (ruling HO; Language ch. 6: "every
    path from the guest's element tree back into the guest is a tick"). That is true of an
    element's output, and false of what the guest is given.
  - The runtime tells the tree's reader of the firing in the tick it fires (Domains and
    Documents ch. 5: "no tick is added").
- **Two ways out, one for Jimmy to choose.**
  - The tree becomes prompt in what the guest was given, and this program is refused. The
    checker then has to see, through a type such as `@unit emit Talk.*`, that a widget
    says something it was given.
  - An event read through a tree is heard a tick late (ruling LT, on hold), and the program
    is legal, going round once a tick.
