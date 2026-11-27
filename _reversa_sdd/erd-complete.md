# ERD Completo — OpenDeck

```mermaid
erDiagram
    DeviceInfo ||--o{ DeviceConfig : "configura"
    DeviceInfo ||--o{ Profile : "possui"
    Profile ||--o{ ActionInstance : "contém em keys/sliders/infobars"
    ActionInstance ||--o{ ActionState : "possui estados"
    ActionInstance ||--o{ ActionInstance : "children (Multi/Toggle)"
    Action ||--o{ ActionInstance : "instancia"
    ApplicationProfiles }o--|| Profile : "mapeia janela -> perfil"
```
