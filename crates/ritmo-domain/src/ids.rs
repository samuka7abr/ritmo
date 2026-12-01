//! Identificadores das entidades. Espelham as chaves `INTEGER PRIMARY KEY` do banco.

macro_rules! id_type {
    ($($name:ident),* $(,)?) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub struct $name(pub i64);
        )*
    };
}

id_type!(
    HabitId,
    SubtaskId,
    ReminderId,
    WaterEntryId,
    MealId,
    SavedMealId,
    TemplateId,
);
