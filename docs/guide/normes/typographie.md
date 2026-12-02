# Typographie

L'onglet **Typographie** règle la composition du texte par langue. Le défaut
charge les règles d'une langue — `française`, `anglaise`, `aucune` — puis
chaque règle peut être reprise à la main.

## Espacements

| Champ | Ce qu'il fait |
| --- | --- |
| **Devant ; : ! ?** | l'espace avant la ponctuation double ; en français, insécable |
| **Après ; : ! ?** | l'espace après la ponctuation double |
| **Après , .** | l'espace après la virgule et le point, hors nombres |
| **Après les points de suspension** | l'espace après `…` en fin de phrase ; supprimée devant `)`, `]`, `}` |
| **Dans les guillemets** | l'espace entre le guillemet et le texte cité |

`3.14` et `1,2` ne sont jamais touchés. Le code inline, les blocs bruts et
les caractères échappés ne reçoivent aucune règle.

## Guillemets

| Champ | Ce qu'il fait |
| --- | --- |
| **Niveau 1** | la paire de guillemets du premier niveau |
| **Niveau 2** | la paire à l'intérieur du niveau 1 |
| **Niveau 3** | la paire à l'intérieur du niveau 2 |
| **Déclencheurs ouvrants** | ce que la frappe reconnaît comme une ouverture |
| **Déclencheurs fermants** | ce que la frappe reconnaît comme une fermeture |

Les paires s'écrivent avec deux caractères : ouvrant puis fermant. En
français : `«»`, `“”`, `‘’`. Les guillemets droits du clavier reçoivent la
même espace intérieure que les guillemets français. Les apostrophes droites
entre deux lettres deviennent l'apostrophe typographique `’`.

## Exemple

```text
Langue               : française
Devant ; : ! ?       : insécable
Après ; : ! ?        : normale
Après , .            : aucune
Points de suspension : fine insécable
Guillemets 1         : «»
Guillemets 2         : “”
```

Le bouton **Réinitialiser aux valeurs de la langue** recharge les règles du
défaut.

## Voir aussi

- [Texte](texte.md)
- [Citations](citations.md)
- [Les normes](../normes.md)
