# Stellar To-Do DApp

A simple decentralized to-do list smart contract built on the Stellar blockchain using Soroban.

---

## Project Description

Stellar To-Do DApp is a smart contract that allows users to create, read, and delete tasks directly on the blockchain. Unlike traditional applications that rely on centralized databases, this system stores data on the Stellar network, making it more transparent and tamper-resistant.

Each task contains a title, description, status, and timestamp. The contract ensures that all tasks are stored persistently and can only be modified through the provided functions.

---

## Features

### 1. Create Tasks
Users can create a new task by providing a title and description.  
Each task will automatically have:
- A unique ID
- A default status (not completed)
- A timestamp based on blockchain time

### 2. View Tasks
Users can retrieve all stored tasks from the blockchain in a single function call.

### 3. Delete Tasks
Tasks can be removed using their unique ID.

### 4. Mark Tasks as Completed
Users can update the status of a task to "completed" using the `mark_done()` function.

---

## Smart Contract Functions

- `create_todo(title, description)`  
  Creates a new task and stores it on the blockchain.

- `get_todos()`  
  Returns all stored tasks.

- `delete_todo(id)`  
  Deletes a task based on its ID.

- `mark_done(id)`  
  Marks a task as completed.

---

## Contract Details

- Network: Stellar Testnet  
- Contract ID:  
  (CDEXGUQNDGXFAYC2PLSEJICYZO7FU4B7XJTRLM42DRWZBAOQ7UIDRPTU)

---

## Technology Used

- Rust
- Soroban SDK
- Stellar Blockchain

---

## How to Use

1. Deploy the contract to the Stellar testnet.
2. Use CLI or Soroban Studio to interact with the contract.
3. Call the available functions:
   - Create tasks
   - View tasks
   - Mark tasks as completed
   - Delete tasks

---

## Conclusion

This project demonstrates how a simple application like a to-do list can be implemented using blockchain technology. It shows how data can be stored in a decentralized way while still maintaining basic application logic such as create, read, update (status), and delete.

---

Stellar To-Do DApp – A simple step into decentralized applications.