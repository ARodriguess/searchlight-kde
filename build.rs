use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    // A interface fica embutida no executável (recurso Qt), já compilada pelo qmlcachegen.
    CxxQtBuilder::new_qml_module(
        QmlModule::new("org.searchlight").qml_file("qml/Searchlight.qml"),
    )
    .qt_module("Quick")
    .file("src/backend.rs")
    .build();
}
