package main

import (
	"net/http"

	"github.com/gin-gonic/gin"
)

type Task struct {
	ID          int    `json:"id"`
	Title       string `json:"title"`
	Description string `json:"description"`
}

var tasks = []Task{}
var nextID = 1

func main() {
	r := gin.Default()

	// GET all tasks
	r.GET("/tasks", func(c *gin.Context) {
		c.JSON(http.StatusOK, tasks)
	})

	// POST create a new task
	r.POST("/tasks", func(c *gin.Context) {
		var newTask Task
		if err := c.ShouldBindJSON(&newTask); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}
		newTask.ID = nextID
		nextID++
		tasks = append(tasks, newTask)
		c.JSON(http.StatusCreated, newTask)
	})

	// GET a task by ID
	r.GET("/tasks/:id", func(c *gin.Context) {
		id := c.Param("id")
		for _, task := range tasks {
			if id == string(rune(task.ID+'0')) { // convert int to string
				c.JSON(http.StatusOK, task)
				return
			}
		}
		c.JSON(http.StatusNotFound, gin.H{"error": "Task not found"})
	})

	// DELETE a task
	r.DELETE("/tasks/:id", func(c *gin.Context) {
		id := c.Param("id")
		for i, task := range tasks {
			if id == string(rune(task.ID+'0')) {
				tasks = append(tasks[:i], tasks[i+1:]...)
				c.JSON(http.StatusOK, gin.H{"message": "Task deleted"})
				return
			}
		}
		c.JSON(http.StatusNotFound, gin.H{"error": "Task not found"})
	})

	r.Run(":8080") // run on localhost:8080
}
