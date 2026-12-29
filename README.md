# 🦀 Student Management System GUI

A desktop-based Student Management System built with **Rust** and **egui**. This application provides an interactive dashboard for managing student records, monitoring academic performance, and organizing student information through a clean graphical user interface.

## 📌 Overview

Student Management System is a desktop application developed as part of my journey in learning Rust programming and GUI application development.

The application focuses on essential student management operations, including creating, viewing, updating, and deleting student records. It also features a dashboard with student statistics, JSON-based data persistence, and a theme switcher supporting Dark Mode and Light Mode.

## ✨ Features

### 📊 Dashboard
- Overview of total students.
- Student statistics based on status.
- Visual student status distribution.
- Recent activity section.

### 👨‍🎓 Student Management
- Add new student records.
- View all registered students.
- Edit existing student information.
- Delete student records.
- Search students by name.
- Manage student status.

### 📁 Data Persistence
- Store student records in JSON format.
- Load existing records when the application starts.
- Save changes to the local JSON database.

### 🛡️ Input Validation
- Validate student names.
- Ensure age is a valid positive number.
- Validate scores within the range of 0–100.
- Prevent invalid student information from being saved.

### 🎨 User Interface
- Dark Mode.
- Light Mode.
- Interactive sidebar navigation.
- Dashboard statistics cards.
- Student data table.
- Delete confirmation dialog.

## 🖥️ Screenshots

### Dark Mode

![Student Management System - Dark Mode]] (<img width="1917" height="1020" alt="Screenshot 2026-12-29 124244" src="https://github.com/user-attachments/assets/e75d4f65-1159-453f-a59b-20b7fa916b6a" />
)

### Light mode
![Student Management System - Light Mode]](<img width="1917" height="1017" alt="Screenshot 2026-12-29 124237" src="https://github.com/user-attachments/assets/fcec88ef-5226-43af-b553-5f912bad0686" />
)

## 🛠️ Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Main programming language |
| egui | Immediate-mode GUI framework |
| eframe | Native desktop application framework |
| Serde | Data serialization and deserialization |
| Serde JSON | JSON data storage and processing |
| Cargo | Rust package manager and build system |

## 📂 Project Structure

```text
student_management_gui/
│
├── assets/
│   └── dashboard-dark.png
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── student.rs
│   ├── database.rs
│   │
│   └── components/
│       ├── mod.rs
│       ├── sidebar.rs
│       ├── dashboard.rs
│       └── student_table.rs
│
├── students.json
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## 🚀 Getting Started

### Prerequisites

Make sure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo (included with Rust installation)

Verify your installation:

```bash
rustc --version
cargo --version
```

### Installation

**1. Clone the repository**

```bash
git clone https://github.com/Raihananandaf/Student-Management-System-GUI.git
```

**2. Navigate to the project directory**

```bash
cd Student-Management-System-GUI
```

**3. Run the application**

```bash
cargo run
```

Cargo will automatically download the required dependencies, compile the project, and launch the application.

## 🎓 Student Status

The application supports four student statuses:

| Status | Description |
|---|---|
| Active | Currently enrolled students |
| Inactive | Students who are currently inactive |
| Graduated | Students who have completed their studies |
| DropOut | Students who have discontinued their studies |

## 💾 Data Storage

Student records are stored locally in `students.json`.

The application uses Serde and Serde JSON to serialize and deserialize student data.

Example:

```json
[
  {
    "id": 1,
    "name": "Raihan",
    "age": 23,
    "score": 90.0,
    "status": "Active"
  }
]
```

## 🎯 Learning Objectives

This project was created to practice and improve my understanding of:

- Rust fundamentals and ownership.
- Structs and enums.
- Modular application architecture.
- GUI development using egui and eframe.
- CRUD operations.
- JSON serialization and deserialization.
- Error handling with Result.
- Application state management.
- Building desktop applications with Rust.

## 🔮 Future Improvements

Potential features for future development:

- [ ] Export student records to CSV.
- [ ] Import student records from external files.
- [ ] Student profile details.
- [ ] Advanced filtering and sorting.
- [ ] Improved dashboard analytics.
- [ ] Additional UI customization.

## 👨‍💻 Author

**Raihan Ananda Firdaus**

- GitHub: [@Raihananandaf](https://github.com/Raihananandaf)

---

**Built with Rust 🦀**

*This project is part of my continuous learning journey in Rust programming and desktop application development.*
